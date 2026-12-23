import { version } from '../../package.json';
import { tauri } from './tauri';

const REPO = 'Oneiros90/fidorust';

export const NEW_ISSUE_URL = `https://github.com/${REPO}/issues/new`;
export const LATEST_RELEASE_URL = `https://github.com/${REPO}/releases/latest`;

export const APP_VERSION = version;

export type Release = {
	/** Like `v1.2.3`. */
	tag: string;
	url: string;
};

/** `null` when it does not start with three numbers. */
function parseVersion(text: string): number[] | null {
	const numbers = /^v?(\d+)\.(\d+)\.(\d+)/i.exec(text.trim());
	return numbers && numbers.slice(1).map(Number);
}

export function isNewerVersion(candidate: string, current: string): boolean {
	const [a, b] = [parseVersion(candidate), parseVersion(current)];
	if (!a || !b) return false;
	const differs = a.findIndex((n, i) => n !== b[i]);
	return differs >= 0 && a[differs] > b[differs];
}

/** The answer of GitHub, `null` when it is not what it should be. */
export function parseRelease(json: { tag_name?: unknown; html_url?: unknown }): Release | null {
	const { tag_name: tag, html_url: url } = json;
	if (typeof tag !== 'string' || typeof url !== 'string') return null;
	if (!new URL(url).href.startsWith(`https://github.com/${REPO}/releases/`)) return null;
	return { tag: tag.startsWith('v') ? tag : `v${tag}`, url };
}

/** The last release when the desktop app is older. In a browser the app is always up to date. */
export async function findUpdate(): Promise<Release | null> {
	if (!(await tauri())) return null;
	try {
		const response = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
			headers: { Accept: 'application/vnd.github+json' }
		});
		const release = response.ok ? parseRelease(await response.json()) : null;
		return release && isNewerVersion(release.tag, APP_VERSION) ? release : null;
	} catch {
		// Offline, most likely.
		return null;
	}
}

/**
 * Open a page in the browser of the user. The desktop app only opens those that its capabilities
 * list, links included.
 */
export async function openPage(url: string) {
	try {
		// Not there in a browser.
		const { openUrl } = await import('@tauri-apps/plugin-opener');
		await openUrl(url);
	} catch {
		window.open(url, '_blank', 'noopener,noreferrer');
	}
}
