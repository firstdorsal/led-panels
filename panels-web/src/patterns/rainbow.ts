import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { hsvToRgb } from './types';
import { globalToLed } from './utils';

export const rainbowPattern: Pattern = {
    name: 'Rainbow',
    getColorAt: (ctx: PatternContext, _params: Record<string, unknown>, x: number, _y: number): RGB => {
        const speed = 50;
        const offset = (ctx.time / speed) % 360;
        const hue = (offset + (x / ctx.width) * 360) % 360;
        return hsvToRgb(hue, 1, 1);
    },
    render: (ctx, params) => {
        const leds = new Map<number, RGB>();
        for (let y = 0; y < ctx.height; y++) {
            for (let x = 0; x < ctx.width; x++) {
                const idx = globalToLed(ctx.panels, x, y);
                if (idx !== null) {
                    leds.set(idx, rainbowPattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
