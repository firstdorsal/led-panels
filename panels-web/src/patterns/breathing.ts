import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { globalToLed } from './utils';

export const breathingPattern: Pattern = {
    name: 'Breathing',
    getColorAt: (ctx: PatternContext, params: Record<string, unknown>, _x: number, _y: number): RGB => {
        const color = (params.color as RGB) || { r: 255, g: 0, b: 0 };
        const speed = 2000;
        const brightness = (Math.sin((ctx.time / speed) * Math.PI * 2) + 1) / 2;
        return {
            r: Math.round(color.r * brightness),
            g: Math.round(color.g * brightness),
            b: Math.round(color.b * brightness),
        };
    },
    render: (ctx, params) => {
        const leds = new Map<number, RGB>();
        for (let y = 0; y < ctx.height; y++) {
            for (let x = 0; x < ctx.width; x++) {
                const idx = globalToLed(ctx.panels, x, y);
                if (idx !== null) {
                    leds.set(idx, breathingPattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
