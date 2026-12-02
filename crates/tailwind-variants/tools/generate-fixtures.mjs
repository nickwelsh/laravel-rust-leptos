import { mkdirSync, writeFileSync } from 'node:fs';
import { upstream } from './upstream.mjs';

const target = new URL('../tests/fixtures/', import.meta.url);
mkdirSync(target, { recursive: true });
function write(name, lines) {
    writeFileSync(new URL(name, target), lines.join('\n') + '\n');
}

// Pick representatives from each group and exercise both winners. The JS resolver
// determines the expected result, including whether a custom class survives.
const config = upstream.getDefaultConfig();
const inputs = new Set();
const samples = [
    '2',
    '3',
    '2/3',
    '75%',
    'sm',
    '2xl',
    '[17px]',
    '[450]',
    '[url(x)]',
    '(--token)',
    'red-600',
    'widget',
    '@container/sidebar',
];
function collect(rules, prefix = '') {
    return rules.flatMap((rule) => {
        if (typeof rule === 'string') return [prefix && rule ? prefix + '-' + rule : prefix + rule];
        if (typeof rule === 'function') {
            if (rule.isThemeGetter) return collect(rule(config.theme), prefix);
            return samples
                .filter((v) => rule(v))
                .slice(0, 3)
                .map((v) => (prefix ? prefix + '-' + v : v));
        }
        return Object.entries(rule).flatMap(([part, children]) =>
            collect(children, prefix ? prefix + '-' + part : part),
        );
    });
}
const examples = Object.fromEntries(Object.entries(config.classGroups).map(([id, rules]) => [id, collect(rules)]));
for (const [id, group] of Object.entries(examples)) {
    const first = group[0],
        last = group.at(-1);
    for (const token of [first, group[Math.floor(group.length / 2)], last].filter(Boolean)) {
        inputs.add(first + ' ' + token);
        inputs.add(token + ' ' + first);
    }
    for (const other of config.conflictingClassGroups[id] ?? []) {
        if (examples[other]?.[0]) {
            inputs.add(first + ' ' + examples[other][0]);
            inputs.add(examples[other][0] + ' ' + first);
        }
    }
}
for (const input of [
    'px-4 pr-2',
    'pr-2 px-4',
    'sm:px-1 px-2 sm:px-4',
    '-mt-3 mt-[2px]',
    'focus:hover:p-1 hover:focus:p-2',
    '[&:nth-child(2)]:p-2 [&:nth-child(2)]:p-4',
    'before:hover:p-2 hover:before:p-4',
    'p-2! !p-3 p-4',
    '[--gap:2px] [--gap:4px]',
    'leading-4 text-lg/8',
    'text-lg/8 leading-4',
    'font-[Inter] font-sans font-[700] font-bold',
    'text-[color:blue] text-[2rem]',
    '@container/sidebar @container-size/wide @container',
    'animate-in animate-spin animate-bounce',
    'unknown unknown text-[calc(100%-2px)] text-sm',
    'w-1/3 w-2/3',
    'contain-size contain-layout contain-none',
    'text-(length:--a) text-lg',
    'font-bold !text-xl/2 !leading-4',
    'md:bg-red-500/60 md:bg-white',
    'bg-[url(https://x.y/a:b)] bg-[url(z)]',
    'ring-2 ring-ring ring-blue-500',
])
    inputs.add(input);
write(
    'merge.tsv',
    Array.from(inputs, (input) => input + '\t' + upstream.twMerge(input)),
);

const flat = {
    base: 'inline-flex px-4',
    variants: {
        tone: { primary: 'bg-blue-500', outline: 'border' },
        gap: { 0: 'gap-0', 2: 'gap-2' },
        busy: { true: 'wait', false: 'ready' },
    },
    defaultVariants: { tone: 'primary', gap: 2 },
    compoundVariants: [
        { tone: ['primary', 'outline'], gap: 0, class: 'compact' },
        { busy: false, class: 'interactive' },
    ],
};
const parts = {
    base: 'ignored',
    slots: { base: 'flex', title: 'text-sm', icon: 'size-4' },
    variants: {
        tone: { primary: { title: 'text-blue-500' }, outline: ['border', 'px-1'] },
        busy: { true: { icon: 'spin' }, false: { title: 'ready' } },
    },
    defaultVariants: { tone: 'primary', busy: true },
    compoundVariants: [{ busy: false, class: { title: 'interactive' } }],
    compoundSlots: [{ tone: ['primary', 'outline'], slots: ['title', 'icon'], class: 'shared' }],
};
const recipes = [];
for (const [name, options] of [
    ['flat', flat],
    ['parts', parts],
    [
        'composed',
        {
            extend: [upstream.tv(flat), upstream.tv(parts)],
            base: 'rounded-lg',
            variants: { tone: { outline: { title: 'font-bold' } }, loud: { true: 'uppercase' } },
            defaultVariants: { tone: 'outline' },
        },
    ],
]) {
    for (const merge of [false, true]) {
        const recipe = upstream.tv(options, { twMerge: merge });
        for (const props of [
            {},
            { tone: 'outline' },
            { busy: false },
            { busy: null },
            { gap: 0, tone: null },
            { gap: 0, busy: false, class: 'px-6' },
            { loud: true, tone: 'outline', className: 'px-5' },
        ]) {
            const value = recipe(props);
            if (typeof value === 'string') recipes.push({ name, merge, props, result: value });
            else
                for (const [slot, resolve] of Object.entries(value)) {
                    for (const local of [
                        {},
                        { class: 'px-8' },
                        { tone: 'primary', busy: false },
                        { busy: null },
                        { tone: 'outline', class: 'px-2', className: 'px-3' },
                    ]) {
                        recipes.push({ name, merge, props, slot, local, result: resolve(local) });
                    }
                }
        }
    }
}
write(
    'recipes.jsonl',
    recipes.map((row) => JSON.stringify(row)),
);
