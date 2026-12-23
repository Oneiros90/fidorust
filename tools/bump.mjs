#!/usr/bin/env node
/** Give the project a new version, everywhere it is written, and commit and tag it. */

import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import * as readline from 'node:readline/promises';

const USAGE = `Usage: node tools/bump.mjs [patch|minor|major|x.y.z] [--push] [--files-only]

Without a version, asks which part to increase.
  --push        push the branch and the tag too
  --files-only  neither commit nor tag (CI)`;

const PARTS = ['major', 'minor', 'patch'];
const SEMVER = /^\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?$/;

/** For each file, what comes before the version, as many times as it is there. */
const JSON_VERSION = /("version"\s*:\s*")[^"]+/;
const lockVersion = (crate) => new RegExp(`(name = "${crate}"\\r?\\nversion = ")[^"]+`);
const FILES = {
	'apps/ui/package.json': [JSON_VERSION],
	// The version of the package is there twice, before those of its dependencies.
	'apps/ui/package-lock.json': [JSON_VERSION, /("packages"[^]*?"version"\s*:\s*")[^"]+/],
	'apps/ui/src-tauri/tauri.conf.json': [JSON_VERSION],
	'Cargo.toml': [/^(version = ")[^"]+/m],
	'Cargo.lock': ['core', 'gpu', 'tauri', 'wasm'].map((name) => lockVersion(`fidorust-${name}`))
};

const root = resolve(import.meta.dirname, '..');

function fail(message) {
	console.error(message);
	process.exit(1);
}

function git(...args) {
	const { status, stdout, stderr } = spawnSync('git', args, { cwd: root, encoding: 'utf8' });
	if (status !== 0) fail((stderr || stdout).trim() || `git ${args.join(' ')} failed`);
	return stdout.trim();
}

function increase(version, part) {
	const numbers = version
		.match(/^\d+\.\d+\.\d+/)[0]
		.split('.')
		.map(Number);
	const i = PARTS.indexOf(part);
	return numbers.map((n, k) => (k < i ? n : k === i ? n + 1 : 0)).join('.');
}

async function askPart(current) {
	if (!process.stdin.isTTY) fail('No terminal to ask in: pass patch, minor, major or x.y.z.');
	const choices = PARTS.toReversed();
	console.log(`Current version: ${current}`);
	choices.forEach((part, i) => console.log(`  ${i + 1}) ${part} → ${increase(current, part)}`));
	const terminal = readline.createInterface({ input: process.stdin, output: process.stdout });
	try {
		for (;;) {
			const answer = (await terminal.question('Which one? ')).trim().toLowerCase();
			const part = choices[Number(answer) - 1] ?? choices.find((part) => part === answer);
			if (part) return part;
		}
	} finally {
		terminal.close();
	}
}

/** Write the version in the files, once it is known that each has a place for it. */
function writeVersion(version) {
	const changed = Object.entries(FILES).map(([name, places]) => {
		const path = resolve(root, name);
		const text = places.reduce(
			(text, place) => {
				if (!place.test(text)) fail(`No version in ${name}`);
				return text.replace(place, (_, before) => before + version);
			},
			readFileSync(path, 'utf8')
		);
		return [path, text];
	});
	for (const [path, text] of changed) writeFileSync(path, text);
}

const args = process.argv.slice(2);
const flags = args.filter((arg) => arg.startsWith('--'));
const [given, ...others] = args.filter((arg) => !arg.startsWith('--'));
if (flags.includes('--help')) {
	console.log(USAGE);
	process.exit();
}
const known = ['--push', '--files-only'];
if (others.length > 0 || flags.some((flag) => !known.includes(flag))) fail(USAGE);

const { version: current } = JSON.parse(
	readFileSync(resolve(root, 'apps/ui/package.json'), 'utf8')
);
const asked = given?.replace(/^v(?=\d)/, '') ?? (await askPart(current));
const version = PARTS.includes(asked) ? increase(current, asked) : asked;
if (!SEMVER.test(version)) fail(`Not a version: ${version}\n\n${USAGE}`);

const tag = `v${version}`;
const isTagging = !flags.includes('--files-only');
if (isTagging && git('tag', '--list', tag)) fail(`The tag ${tag} is already there`);

writeVersion(version);
console.log(`The version is now ${version}`);

if (isTagging) {
	git('add', '--', ...Object.keys(FILES));
	git('commit', '-m', `Bump version to ${version}.`);
	git('tag', tag);
	console.log(`Committed and tagged ${tag}`);
	if (flags.includes('--push')) {
		git('push', 'origin', 'HEAD', tag);
		console.log(`Pushed the branch and ${tag}`);
	} else {
		console.log(`To release it: git push origin HEAD ${tag}`);
	}
}
