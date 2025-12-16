import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { globalToLed } from './utils';

export const barPattern: Pattern = {
    name: 'Bar',
    getColorAt: (ctx: PatternContext, params: Record<string, unknown>, x: number, _y: number): RGB => {
        const color = (params.color as RGB) || { r: 255, g: 0, b: 0 };
        const speed = 100;
        const barWidth = 2;
        const position = Math.floor((ctx.time / speed) % (ctx.width + barWidth)) - barWidth;
        if (x >= position && x < position + barWidth) {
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
                    leds.set(idx, barPattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
