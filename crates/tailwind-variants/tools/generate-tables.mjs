import { writeFileSync } from 'node:fs';
import { upstream } from './upstream.mjs';

const config = upstream.getDefaultConfig();
const validators = new Map(Object.entries(upstream.validators).map(([name, fn]) => [fn, name.slice(2)]));
const themeKeys = Object.fromEntries(Object.keys(config.theme).map((key) => [key, key]));
const rows = ['# Generated from tailwind-variants 4.1.0. See tools/generate-tables.mjs and THIRD-PARTY.'];
function flatten(entries, prefix = '') {
    return entries.flatMap((entry) => {
        if (typeof entry === 'string') return [prefix && entry ? prefix + '-' + entry : prefix + entry];
        if (typeof entry === 'function') {
            if (entry.isThemeGetter) return [prefix + '$' + entry(themeKeys)];
            if (!validators.has(entry)) throw new Error('Unknown validator ' + entry);
            return [prefix + '?' + validators.get(entry)];
        }
        return Object.entries(entry).flatMap(([key, children]) => flatten(children, prefix ? prefix + '-' + key : key));
    });
}
for (const [section, groups] of Object.entries(config)) {
    if (typeof groups === 'number' || Array.isArray(groups)) {
        rows.push([section, ...[].concat(groups)].join('\t'));
        continue;
    }
    for (const [name, rules] of Object.entries(groups)) {
        rows.push([section, name, ...flatten(rules)].join('\t'));
    }
}
writeFileSync(new URL('../src/defaults.tsv', import.meta.url), rows.join('\n') + '\n');
