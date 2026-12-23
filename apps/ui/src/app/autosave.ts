const DELAY_MS = 400;

/** Saves when nothing has changed for a while, or the page is about to close. */
export class Autosave {
	#timer: ReturnType<typeof setTimeout> | undefined;
	#started = false;

	constructor(private readonly save: () => void) {}

	/** Until then the app may still be loading what was saved. */
	start() {
		this.#started = true;
		window.addEventListener('pagehide', this.#saveNow);
		document.addEventListener('visibilitychange', () => {
			if (document.visibilityState === 'hidden') this.#saveNow();
		});
		this.schedule();
	}

	schedule() {
		if (!this.#started) return;
		clearTimeout(this.#timer);
		this.#timer = setTimeout(this.#saveNow, DELAY_MS);
	}

	#saveNow = () => {
		clearTimeout(this.#timer);
		this.save();
	};
}
