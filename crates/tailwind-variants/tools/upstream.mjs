// Pass the extracted tailwind-variants npm package directory as the argument.
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const directory = resolve(process.argv[2] ?? 'node_modules/tailwind-variants');
const manifest = JSON.parse(readFileSync(resolve(directory, 'package.json'), 'utf8'));
if (manifest.name !== 'tailwind-variants' || manifest.version !== '4.1.0') {
    throw new Error('Expected tailwind-variants@4.1.0');
}

export const upstream = await import(pathToFileURL(resolve(directory, 'dist/config-entry.js')));
