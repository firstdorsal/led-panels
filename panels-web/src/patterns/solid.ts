import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { globalToLed } from './utils';

export const solidPattern: Pattern = {
    name: 'Solid',
    getColorAt: (_ctx: PatternContext, params: Record<string, unknown>, _x: number, _y: number): RGB => {
        return (params.color as RGB) || { r: 255, g: 0, b: 0 };
    },
    render: (ctx, params) => {
        const leds = new Map<number, RGB>();
        for (let y = 0; y < ctx.height; y++) {
            for (let x = 0; x < ctx.width; x++) {
                const idx = globalToLed(ctx.panels, x, y);
                if (idx !== null) {
                    leds.set(idx, solidPattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
