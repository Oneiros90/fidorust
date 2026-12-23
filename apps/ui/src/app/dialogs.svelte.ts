import type { ExportFormat } from '../export/options';
import type { PropFormField } from '../lib/propForm';
import type { SettingsSection } from './tools';

export type UnresolvedComponent = { name: string; count: number };

export type Confirm = {
	title: string;
	body: string;
	/** Text of the button that goes on. */
	action: string;
	danger?: boolean;
	onConfirm: () => void;
};

export type DialogState =
	| ({ kind: 'confirm' } & Confirm)
	| { kind: 'message'; title?: string; body: string }
	| { kind: 'openProject'; onOpen: () => void; onInclude: () => void }
	| { kind: 'unresolvedComponents'; items: UnresolvedComponent[] }
	| { kind: 'deleteLayer'; index: number }
	| { kind: 'properties'; fields: PropFormField[] }
	| { kind: 'projectSettings'; section: SettingsSection }
	| { kind: 'sheetSettings' }
	| { kind: 'export'; format: ExportFormat }
	/** The link is `null` while it is being made. */
	| { kind: 'shareLink'; url: string | null }
	| { kind: 'shareFcd'; text: string }
	| { kind: 'license'; onActivated: () => void }
	| { kind: 'autoroute' }
	| { kind: 'about' }
	| { kind: 'technologies' };

/** There is at most one dialog. */
export class Dialogs {
	current = $state.raw<DialogState | null>(null);

	open(dialog: DialogState) {
		this.current = dialog;
	}

	confirm(options: Confirm) {
		this.open({ kind: 'confirm', ...options });
	}

	showError(error: unknown) {
		this.open({ kind: 'message', body: String(error) });
	}

	close = () => {
		this.current = null;
	};

	/** Close the dialog, which takes its props away, then go on: it may open another one. */
	finish(goOn: () => void) {
		this.close();
		goOn();
	}
}
