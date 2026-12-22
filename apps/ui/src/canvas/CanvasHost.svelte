<script lang="ts">
	import { untrack } from 'svelte';
	import { getAppSession } from '../app/appContext';
	import type { Engine } from '../app/engine.svelte';
	import { canvasLocal, dpr, paneFromClient } from '../lib/canvasCoords';
	import {
		dblClickOpensProperties,
		parseEdit,
		textOverlayLayout,
		type TextEdit
	} from '../lib/textEdit';
	import NameTooltip from './NameTooltip.svelte';
	import TextEditor from './TextEditor.svelte';
	import {
		abortRightMarquee,
		commitRightMarquee,
		copyMod,
		isPanInput,
		makeStamp,
		maybeBeginRightMarquee,
		syncDuplicate,
		type RightGesture
	} from './canvasPointers';
	import { listenPinch, makeWheelReader } from './trackpad';

	let { pane = 0 }: { pane?: number } = $props();

	const app = getAppSession();
	let engine = $derived(app.engine);

	let canvas: HTMLCanvasElement | undefined;
	let wrap: HTMLDivElement | undefined;
	let space = $state(false);
	let panning = $state(false);
	let textEdit = $state.raw<TextEdit | null>(null);
	/** Mouse position over this canvas, in CSS pixels. */
	let cursor = $state.raw<{ x: number; y: number } | null>(null);
	let wrapWidth = $state(0);
	let wrapHeight = $state(0);

	let rightGesture: RightGesture | null = null;
	let skipNextContextMenu = false;

	const isActive = $derived((app.status.active_pane ?? 0) === pane);

	$effect(() => {
		if (pane !== 0) return;
		const stage = document.querySelector('.stage');
		if (!(stage instanceof HTMLElement)) return;
		const outside = (e: Event) => {
			if (!(e instanceof PointerEvent)) return;
			if (!padLinkActive() || panning || space || textEdit) return;
			if (e.button === 1 || e.button === 2) return;
			const target = e.target;
			if (!(target instanceof Element) || !target.closest('.splitter')) return;
			if (e.type === 'pointerdown' && e.button === 0) linkPointer('down', e);
			else if (e.type === 'pointerup' && e.button === 0) linkPointer('up', e);
			else if (e.type === 'pointermove') linkPointer('move', e);
		};
		stage.addEventListener('pointerdown', outside);
		stage.addEventListener('pointermove', outside);
		stage.addEventListener('pointerup', outside);
		return () => {
			stage.removeEventListener('pointerdown', outside);
			stage.removeEventListener('pointermove', outside);
			stage.removeEventListener('pointerup', outside);
		};
	});

	const canvasCursor = $derived(
		panning
			? 'grabbing'
			: space || app.status.tool === 'pan'
				? 'grab'
				: app.status.duplicate_drag && isActive
					? 'copy'
					: app.status.tool === 'select'
						? isActive && app.status.hover_hit
							? 'pointer'
							: 'default'
						: 'crosshair'
	);

	const tooltipsAllowed = $derived(!textEdit && !app.ui.nameEdit && !app.ctxMenu);
	const tooltipName = $derived(
		isActive && !panning && tooltipsAllowed && !app.ui.showNames
			? app.status.hover_instance_name
			: null
	);
	const nameEdit = $derived(app.ui.nameEdit?.pane === pane ? app.ui.nameEdit : null);

	/** CSS pixels in this canvas; follows zoom and pan. */
	function worldToCss(wx: number, wy: number) {
		const { pane_zoom: zoom, pane_pan_x: panX, pane_pan_y: panY } = app.status;
		return {
			x: (wx * zoom[pane] + panX[pane]) / dpr(),
			y: (wy * zoom[pane] + panY[pane]) / dpr()
		};
	}

	/** Every name on the sheet, hanging from the centre of its object. */
	const allNames = $derived.by(() => {
		// A new status comes with every change to the drawing or the view.
		if (!engine || !app.status || !app.ui.showNames || !tooltipsAllowed) return [];
		const labels = JSON.parse(engine.query((wasm) => wasm.name_labels_json_on(pane))) as {
			name: string;
			hovered: boolean;
			wx: number;
			wy: number;
		}[];
		return labels
			.map(({ name, hovered, wx, wy }) => ({ name, front: hovered, ...worldToCss(wx, wy) }))
			.filter(({ x, y }) => x >= 0 && y >= 0 && x <= wrapWidth && y <= wrapHeight);
	});

	const tryStamp = makeStamp();
	const readWheel = makeWheelReader();

	function onMiddleDown(e: MouseEvent) {
		if (e.button !== 1) return;
		if ((app.status.active_pane ?? 0) !== pane) return;
		if (tryStamp(engine, textEdit)) e.preventDefault();
	}

	function resizeCanvas() {
		if (!canvas || !wrap || !engine) return;
		const r = wrap.getBoundingClientRect();
		const scale = dpr();
		canvas.width = Math.max(1, Math.floor(r.width * scale));
		canvas.height = Math.max(1, Math.floor(r.height * scale));
		canvas.style.width = `${r.width}px`;
		canvas.style.height = `${r.height}px`;
		const fitThisPane = app.fitSplitPane === pane && r.width > 1 && r.height > 1;
		if (fitThisPane) app.fitSplitPane = null;
		engine.query((wasm) => {
			wasm.resize_pane(pane, canvas!.width, canvas!.height);
			if (fitThisPane) wasm.fit_pane_keeping_active(pane);
			wasm.render();
		});
	}

	function local(e: { clientX: number; clientY: number }) {
		if (!canvas) return { x: 0, y: 0 };
		return canvasLocal(canvas, e.clientX, e.clientY);
	}

	function syncEditPos() {
		const current = untrack(() => textEdit);
		if (!current || !engine) return;
		try {
			const p = JSON.parse(
				engine.query((wasm) => wasm.world_to_screen_json_on(pane, current.wx, current.wy))
			) as {
				x: number;
				y: number;
				zoom: number;
			};
			if (current.screenX === p.x && current.screenY === p.y && current.zoom === p.zoom) return;
			textEdit = { ...current, screenX: p.x, screenY: p.y, zoom: p.zoom };
		} catch {
			/* keep last layout */
		}
	}

	function openEdit(raw: string) {
		const next = parseEdit(raw);
		if (!next) return;
		textEdit = next;
	}

	function commitEdit(value: string) {
		if (!engine) return;
		engine.query((wasm) => {
			wasm.commit_text_edit(value);
		});
		textEdit = null;
		engine.mutate(() => {});
	}

	function cancelEdit() {
		if (!engine) return;
		engine.query((wasm) => {
			wasm.cancel_text_edit();
		});
		textEdit = null;
		engine.mutate(() => {});
	}

	function finishRightMarquee(sx: number, sy: number, clientX: number, clientY: number) {
		if (!engine) return;
		rightGesture = null;
		commitRightMarquee(engine, pane, sx, sy, clientX, clientY, app);
	}

	function abortRightGesture() {
		abortRightMarquee(engine, pane, rightGesture);
		rightGesture = null;
	}

	function padLinkActive() {
		return app.status.tool === 'pad-link';
	}

	function linkPointer(phase: 'down' | 'move' | 'up', e: { clientX: number; clientY: number }) {
		const eng = engine;
		if (!eng) return;
		const hit = paneFromClient(e.clientX, e.clientY);
		if (!hit) return;
		const payload = JSON.stringify({ phase, pane: hit.pane, sx: hit.sx, sy: hit.sy });
		eng.mutate((wasm) => {
			wasm.hover_pane(hit.pane);
			wasm.ext_command('padlink.pointer', payload);
		});
	}

	/** Confirm the name being edited before the selection it applies to changes. */
	function settleNameEdit() {
		if (app.ui.nameEdit && document.activeElement instanceof HTMLElement) {
			document.activeElement.blur();
		}
	}

	function down(e: PointerEvent) {
		settleNameEdit();
		if (e.button === 2) {
			e.preventDefault();
			if (padLinkActive()) return;
			if (!engine || !canvas || textEdit) return;
			if ((e.buttons & 1) !== 0) return;
			const p = local(e);
			rightGesture = {
				kind: 'pending',
				startX: p.x,
				startY: p.y,
				clientX: e.clientX,
				clientY: e.clientY,
				shift: e.shiftKey
			};
			skipNextContextMenu = false;
			try {
				canvas.setPointerCapture(e.pointerId);
			} catch {
				/* no active pointer (synthetic events) or already captured */
			}
			return;
		}
		if (!engine || !canvas || textEdit) return;
		try {
			canvas.setPointerCapture(e.pointerId);
		} catch {
			/* no active pointer (synthetic events) or already captured */
		}
		if (padLinkActive() && !isPanInput(space, e.button, app.status.tool)) {
			linkPointer('down', e);
			return;
		}
		if (isPanInput(space, e.button, app.status.tool)) panning = true;
		const p = local(e);
		engine.mutate(
			(wasm) => {
				wasm.pointer_down_on(pane, p.x, p.y, e.shiftKey, space || e.button === 1);
				wasm.set_move_duplicate(copyMod(e));
				if (e.detail >= 2) {
					wasm.pointer_up_on(pane, p.x, p.y);
				}
			},
			{ refreshFirst: true }
		);
	}

	function move(e: PointerEvent) {
		cursor = { x: e.offsetX, y: e.offsetY };
		// Moving over the other pane would activate it and swap the selection being renamed.
		if (app.ui.nameEdit && !nameEdit) return;
		if (!engine || textEdit) return;
		if (e.button === 1 && (e.buttons & 4) !== 0) {
			e.preventDefault();
			if ((app.status.active_pane ?? 0) === pane) tryStamp(engine, textEdit);
		}
		if (padLinkActive() && !panning && !space) {
			linkPointer('move', e);
			return;
		}
		const p = local(e);
		if (rightGesture && engine) {
			const next = maybeBeginRightMarquee(engine, pane, rightGesture, e, p, app.status.tool);
			if (next) {
				rightGesture = next;
				return;
			}
		}
		if (rightGesture?.kind === 'marquee') {
			rightGesture = {
				kind: 'marquee',
				x: p.x,
				y: p.y,
				clientX: e.clientX,
				clientY: e.clientY
			};
		}
		engine.mutate(
			(wasm) => {
				wasm.set_move_duplicate(copyMod(e));
				wasm.pointer_move_on(pane, p.x, p.y);
			},
			{ refreshFirst: true }
		);
	}

	function leave(e: PointerEvent) {
		cursor = null;
		if (!engine || textEdit || panning || e.buttons !== 0) return;
		if (app.ctxMenu || app.status.duplicate_drag) return;
		if (padLinkActive()) {
			engine.mutate(
				(wasm) => {
					wasm.clear_hover();
					wasm.ext_command('padlink.pointer', JSON.stringify({ phase: 'leave' }));
				},
				{ refreshFirst: true }
			);
			return;
		}
		engine.mutate(
			(wasm) => {
				wasm.clear_hover();
			},
			{ refreshFirst: true }
		);
	}

	function up(e: PointerEvent) {
		if (e.button === 2) {
			if (padLinkActive()) return;
			if (rightGesture?.kind === 'marquee') {
				const p = local(e);
				finishRightMarquee(p.x, p.y, e.clientX, e.clientY);
				skipNextContextMenu = true;
			}
			return;
		}
		if (!engine || textEdit) return;
		if (e.button === 0 && padLinkActive() && !panning && !space) {
			linkPointer('up', e);
			return;
		}
		if (e.button === 1) {
			e.preventDefault();
			if (!panning) return;
		}
		panning = false;
		const p = local(e);
		engine.mutate(
			(wasm) => {
				wasm.set_move_duplicate(copyMod(e));
				wasm.pointer_up_on(pane, p.x, p.y);
			},
			{ refreshFirst: true }
		);
	}

	function wheel(e: WheelEvent) {
		if (!engine || !canvas) return;
		e.preventDefault();
		const action = readWheel(e);
		if (!action) return;
		if (action.kind === 'zoom') {
			pinch(e, action.factor);
			return;
		}
		const p = local(e);
		changeView((wasm) => {
			if (action.kind === 'step') wasm.wheel_on(pane, p.x, p.y, action.delta);
			else wasm.pan_on(pane, p.x, p.y, action.dx * dpr(), action.dy * dpr());
		});
		if (action.kind === 'pan' && padLinkActive() && !textEdit) linkPointer('move', e);
	}

	function pinch(at: { clientX: number; clientY: number }, factor: number) {
		const p = local(at);
		changeView((wasm) => wasm.zoom_on(pane, p.x, p.y, factor));
	}

	function changeView(change: (wasm: Engine['app']) => void) {
		if (!engine) return;
		// Zooming the other pane activates it.
		if (!nameEdit) settleNameEdit();
		engine.query((wasm) => {
			change(wasm);
			wasm.render();
		});
		syncEditPos();
		engine.refresh();
	}

	function dblclick(e: MouseEvent) {
		if (!engine || textEdit) return;
		const p = local(e);
		let raw = 'null';
		engine.mutate((wasm) => {
			raw = wasm.dblclick_on(pane, p.x, p.y);
			openEdit(raw);
		});
		if (dblClickOpensProperties(raw)) app.openProperties();
	}

	function onCtx(e: MouseEvent) {
		e.preventDefault();
		e.stopPropagation();
		if (skipNextContextMenu) {
			skipNextContextMenu = false;
			return;
		}
		if (padLinkActive() && app.pro.padLinkContext(e.clientX, e.clientY)) return;
		if (rightGesture?.kind === 'marquee') {
			const p = local(e);
			finishRightMarquee(p.x, p.y, e.clientX, e.clientY);
			return;
		}
		rightGesture = null;
		if (!engine || textEdit) return;
		const p = local(e);
		if (engine.query((wasm) => wasm.pointer_right_on(pane, p.x, p.y))) {
			engine.mutate(() => {});
			return;
		}
		engine.mutate((wasm) => {
			wasm.prepare_context_menu_on(pane, p.x, p.y);
		});
		app.openContextMenu(e.clientX, e.clientY);
	}

	function attachWrap(node: HTMLDivElement) {
		wrap = node;
		const ro = new ResizeObserver(() => {
			resizeCanvas();
			syncEditPos();
		});
		ro.observe(node);
		return () => {
			ro.disconnect();
			if (wrap === node) wrap = undefined;
		};
	}

	const attachCanvas = $derived.by(() => {
		const eng = engine;
		const p = pane;
		return (node: HTMLCanvasElement) => {
			canvas = node;
			const cleanup = eng?.attachPaneCanvas(p, node);
			const stopPinch = listenPinch(node, pinch);
			untrack(() => resizeCanvas());
			return () => {
				stopPinch();
				cleanup?.();
				if (canvas === node) canvas = undefined;
			};
		};
	});

	const overlay = $derived.by(() => (textEdit ? textOverlayLayout(textEdit, dpr()) : null));
</script>

<svelte:window
	onkeydown={(e) => {
		if (textEdit) return;
		if (e.code === 'Space') space = true;
		if (e.key === 'Control' || e.key === 'Meta') syncDuplicate(engine, e);
		if (e.altKey && e.key === 'Enter' && engine && (app.status.active_pane ?? 0) === pane) {
			e.preventDefault();
			engine.mutate((wasm) => {
				openEdit(wasm.begin_selected_text_edit());
			});
		}
	}}
	onkeyup={(e) => {
		if (e.code === 'Space') space = false;
		if (e.key === 'Control' || e.key === 'Meta') syncDuplicate(engine, e);
	}}
	onmousedowncapture={onMiddleDown}
/>

<div class="wrap" bind:clientWidth={wrapWidth} bind:clientHeight={wrapHeight} {@attach attachWrap}>
	<canvas
		data-pane={pane}
		{@attach attachCanvas}
		onpointerenter={() => {
			if (!textEdit && !app.ui.nameEdit) app.hoverPane(pane);
		}}
		onpointerdown={down}
		onpointermove={move}
		onpointerup={up}
		onpointerleave={leave}
		onpointercancel={() => {
			panning = false;
			abortRightGesture();
			if (padLinkActive()) engine?.extCommand('padlink.cancel', '{}');
		}}
		onmousedown={onMiddleDown}
		onauxclick={(e) => {
			if (e.button === 1) e.preventDefault();
		}}
		ondblclick={dblclick}
		onwheel={wheel}
		oncontextmenu={onCtx}
		style:cursor={canvasCursor}
	></canvas>
	{#if tooltipName && cursor}
		<NameTooltip
			name={tooltipName}
			x={cursor.x}
			y={cursor.y}
			boundsWidth={wrapWidth}
			boundsHeight={wrapHeight}
		/>
	{/if}
	{#each allNames as label, i (i)}
		<NameTooltip {...label} gapX={5} gapY={5} boundsWidth={wrapWidth} boundsHeight={wrapHeight} />
	{/each}
	{#if nameEdit}
		<NameTooltip
			name={nameEdit.name}
			{...worldToCss(nameEdit.wx, nameEdit.wy)}
			boundsWidth={wrapWidth}
			boundsHeight={wrapHeight}
			label={app.t.propInstanceName}
			onCommit={app.commitRename}
			onCancel={app.cancelRename}
		/>
	{/if}
	{#if overlay}
		<TextEditor
			text={overlay.text}
			x={overlay.x}
			y={overlay.y}
			fontSize={overlay.fontSize}
			charWidth={overlay.charWidth}
			angle={overlay.angle}
			italic={overlay.italic}
			mirrored={overlay.mirrored}
			onCommit={commitEdit}
			onCancel={cancelEdit}
		/>
	{/if}
</div>

<style>
	.wrap {
		flex: 1;
		min-width: 0;
		min-height: 0;
		position: relative;
		background: var(--canvas-bg);
	}
	canvas {
		display: block;
		width: 100%;
		height: 100%;
		touch-action: none;
	}
</style>
