import { SvelteMap } from 'svelte/reactivity';

/** Previews drawn in a row, before the browser gets its turn back. */
const MAX_IN_A_ROW = 6;
/** Milliseconds that must be left to draw another one. */
const MIN_TIME_LEFT = 4;

function whenIdle(run: (timeLeft: () => number) => void) {
	if ('requestIdleCallback' in window) {
		requestIdleCallback((deadline) => run(() => deadline.timeRemaining()), { timeout: 200 });
	} else {
		// Safari does not say how much time there is.
		requestAnimationFrame(() => run(() => Infinity));
	}
}

/** Previews of the library components, drawn a few at a time when there is nothing else to do. */
export class PreviewCache {
	#svgs = $state.raw(new SvelteMap<string, string>());
	/** Names of components, first the one that has been waiting longest. */
	#queue = new Set<string>();
	#scheduled = false;

	constructor(private readonly draw: (name: string) => string) {}

	get(name: string): string | undefined {
		return this.#svgs.get(name);
	}

	request(name: string) {
		this.#queue.add(name);
		this.#schedule();
	}

	/** Those on the screen are requested again. */
	clear() {
		this.#svgs = new SvelteMap();
		this.#queue.clear();
	}

	#schedule() {
		if (this.#scheduled) return;
		this.#scheduled = true;
		whenIdle((timeLeft) => {
			this.#scheduled = false;
			let drawn = 0;
			for (const name of this.#queue) {
				if (drawn === MAX_IN_A_ROW || (drawn > 0 && timeLeft() <= MIN_TIME_LEFT)) break;
				this.#queue.delete(name);
				this.#svgs.set(name, this.draw(name));
				drawn += 1;
			}
			if (this.#queue.size > 0) this.#schedule();
		});
	}
}
