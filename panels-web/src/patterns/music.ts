import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { globalToLed } from './utils';

// Noise function for organic bar movement
const noise = (col: number, t: number): number => {
    const v1 = Math.sin(col * 0.5 + t * 0.003) * 0.5 + 0.5;
    const v2 = Math.sin(col * 1.3 + t * 0.005 + 1.5) * 0.3 + 0.3;
    const v3 = Math.sin(col * 0.7 + t * 0.007 + 3.0) * 0.2 + 0.2;
    const beat = Math.pow(Math.sin(t * 0.008) * 0.5 + 0.5, 2) * 0.3;
    return Math.min(1, v1 + v2 + v3 + beat) * 0.9;
};

export const musicPattern: Pattern = {
    name: 'Music',
    getColorAt: (ctx: PatternContext, _params: Record<string, unknown>, x: number, y: number): RGB => {
        const maxBarHeight = 10;
        const barHeight = noise(x, ctx.time);
        const currentHeight = Math.floor(barHeight * maxBarHeight);
        const fromBottom = ctx.height - 1 - y;

        if (fromBottom < currentHeight) {
            const heightRatio = fromBottom / maxBarHeight;
            // Red (0) -> Yellow (0.5) -> Green (1)
            const r = heightRatio < 0.5 ? 255 : Math.round(255 * (1 - (heightRatio - 0.5) * 2));
            const g = Math.min(255, Math.round(heightRatio * 2 * 255));
            return { r, g, b: 0 };
        }
        return { r: 0, g: 0, b: 0 };
    },
    render: (ctx, params) => {
        const leds = new Map<number, RGB>();
        for (let y = 0; y < ctx.height; y++) {
            for (let x = 0; x < ctx.width; x++) {
                const idx = globalToLed(ctx.panels, x, y);
                if (idx !== null) {
                    leds.set(idx, musicPattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
