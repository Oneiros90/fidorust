/** What the app and the interface of the Pro module offer each other. */

export type ProHost = {
	t: {
		proActive: string;
		proActiveBody: string;
		proDeactivate: string;
		close: string;
	};
	/** Give up the license. */
	deactivate: () => void;
	/** Close the overlay. */
	exit: () => void;
};

export type ProPack = {
	/** Show the overlay. Returns what removes it. */
	mount: (target: HTMLElement, host: ProHost) => () => void;
	/** Give the interface the colours of the circuit view, or take them back. */
	setCircuitChrome: (on: boolean) => void;
};
