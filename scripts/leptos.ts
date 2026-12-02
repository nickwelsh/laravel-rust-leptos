import { execFileSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { delimiter, dirname, resolve, sep } from 'node:path';
import type { Plugin } from 'vite';

const require = createRequire(import.meta.url);
const crate = 'resources/leptos';
const rustCrates = [crate, 'crates/inertia-leptos', 'crates/tailwind-variants', 'crates/tailwind-variants-macros'];
const sourceDirs = rustCrates.map((dir) => resolve(dir, 'src'));
const manifests = [
    ...rustCrates.map((dir) => resolve(dir, 'Cargo.toml')),
    resolve('Cargo.toml'),
    resolve('Cargo.lock'),
];

function build(debug: boolean) {
    // Use the compiler that owns rustup's wasm target, even with another system Rust on PATH.
    const rustc = execFileSync('rustup', ['which', 'rustc'], { encoding: 'utf8' }).trim();
    execFileSync(
        process.execPath,
        [
            require.resolve('wasm-pack/run.js'),
            'build',
            crate,
            '--target',
            'web',
            debug ? '--dev' : '--release',
            '--locked',
        ],
        {
            stdio: 'inherit',
            env: {
                ...process.env,
                PATH: [dirname(rustc), process.env.PATH].join(delimiter),
                CARGO_TARGET_DIR: resolve('target/leptos'),
                CARGO_BUILD_BUILD_DIR: resolve('target/leptos/build'),
            },
        },
    );
}

export default function leptos(): Plugin {
    return {
        name: 'leptos',
        configResolved(config) {
            if (!config.build.ssr) build(config.command === 'serve');
        },
        configureServer(server) {
            server.watcher.add([...sourceDirs, ...manifests]);
        },
        handleHotUpdate({ file, server }) {
            if (sourceDirs.some((dir) => file.startsWith(dir + sep)) || manifests.includes(file)) {
                build(true);
                server.ws.send({ type: 'full-reload' });
                return [];
            }
        },
    };
}

if (import.meta.main) build(false);
