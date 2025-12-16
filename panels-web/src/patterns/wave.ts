import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { globalToLed } from './utils';

export const wavePattern: Pattern = {
    name: 'Wave',
    getColorAt: (ctx: PatternContext, params: Record<string, unknown>, x: number, y: number): RGB => {
        const color = (params.color as RGB) || { r: 0, g: 100, b: 255 };
        const speed = 100;
        const waveHeight = 10;
        const amplitude = 4;
        const frequency = 0.4;
        const timeOffset = ctx.time / speed;

        const waveTop = Math.round((Math.sin(x * frequency + timeOffset) + 1) / 2 * amplitude + (waveHeight - amplitude) / 2);
        const fromBottom = ctx.height - 1 - y;

        if (fromBottom < waveTop) {
            return color;
        }
        return { r: 0, g: 0, b: 0 };
    },
    render: (ctx, params) => {
        const leds = new Map<number, RGB>();
        for (let y = 0; y < ctx.height; y++) {
            for (let x = 0; x < ctx.width; x++) {
                const idx = globalToLed(ctx.panels, x, y);
                if (idx !== null) {
                    leds.set(idx, wavePattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
