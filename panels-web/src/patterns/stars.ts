import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { hash } from './types';
import { globalToLed } from './utils';

export const starsPattern: Pattern = {
    name: 'Stars',
    getColorAt: (ctx: PatternContext, params: Record<string, unknown>, x: number, y: number): RGB => {
        const color = (params.color as RGB) || { r: 255, g: 255, b: 255 };
        const size = 10;
        const fromBottom = ctx.height - 1 - y;

        // Only render in 10x10 area
        if (x >= size || fromBottom >= size) {
            return { r: 0, g: 0, b: 0 };
        }

        const t1 = Math.floor(ctx.time / 100);
        const t2 = Math.floor(ctx.time / 150);
        const t3 = Math.floor(ctx.time / 200);

        const sparkle1 = hash(x, fromBottom, t1) > 0.92 ? 1 : 0;
        const sparkle2 = hash(x + 100, fromBottom, t2) > 0.95 ? 0.6 : 0;
        const sparkle3 = hash(x + 200, fromBottom, t3) > 0.90 ? 0.3 : 0;

        const brightness = Math.min(1, sparkle1 + sparkle2 + sparkle3);

        if (brightness > 0) {
            return {
                r: Math.round(color.r * brightness),
                g: Math.round(color.g * brightness),
                b: Math.round(color.b * brightness),
            };
        }
        return { r: 0, g: 0, b: 0 };
    },
    render: (ctx, params) => {
        const leds = new Map<number, RGB>();
        for (let y = 0; y < ctx.height; y++) {
            for (let x = 0; x < ctx.width; x++) {
                const idx = globalToLed(ctx.panels, x, y);
                if (idx !== null) {
                    leds.set(idx, starsPattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
