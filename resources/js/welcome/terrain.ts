import { clock, draw, frame, frameLoop, init, surface, type Frame } from 'vgpu';

import shader from './terrain.wgsl';

const COLUMNS = 560;
const ROWS = 320;
const INTRO_SECONDS = 2.4;

export async function renderTerrain(canvas: HTMLCanvasElement, signal: AbortSignal): Promise<void> {
    signal.throwIfAborted();
    const gpu = await init();
    const dispose = () => gpu.dispose();
    try {
        signal.throwIfAborted();
        const output = surface(gpu, canvas, { dpr: [1, 2], clearColor: [0, 0, 0, 0] });

        const terrain = draw(gpu, {
            shader,
            vertices: 6,
            instances: COLUMNS * ROWS,
            blend: {
                color: { src: 'one', dst: 'one-minus-src-alpha' },
                alpha: { src: 'one', dst: 'one-minus-src-alpha' },
            },
        });

        await terrain.compile(output);
        signal.throwIfAborted();

        const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
        const time = clock(gpu);

        const drawTerrain = (currentFrame: Frame) => {
            terrain.set({
                params: {
                    resolution: output.size,
                    time: reducedMotion ? 0 : time.time,
                    intro: reducedMotion ? 1 : 1 - (1 - Math.min(1, time.time / INTRO_SECONDS)) ** 3,
                    pixelRatio: output.dpr,
                    aspect: output.size[0] / output.size[1],
                    columns: COLUMNS,
                    rows: ROWS,
                },
            });
            currentFrame.pass(output, terrain);
        };
        if (reducedMotion) {
            const redraw = () => frame(gpu, drawTerrain);
            redraw();
            window.addEventListener('resize', redraw, { signal });
        } else {
            frameLoop(gpu, drawTerrain);
        }
        signal.addEventListener('abort', dispose, { once: true });
    } catch (error) {
        dispose();
        throw error;
    }
}
