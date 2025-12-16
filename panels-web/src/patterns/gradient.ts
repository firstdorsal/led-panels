import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { globalToLed } from './utils';

export const gradientPattern: Pattern = {
    name: 'Gradient',
    getColorAt: (ctx: PatternContext, params: Record<string, unknown>, x: number, _y: number): RGB => {
        const colorA = (params.colorA as RGB) || { r: 255, g: 0, b: 0 };
        const colorB = (params.colorB as RGB) || { r: 0, g: 0, b: 255 };
        const t = ctx.width > 1 ? x / (ctx.width - 1) : 0;
        return {
            r: Math.round(colorA.r + (colorB.r - colorA.r) * t),
            g: Math.round(colorA.g + (colorB.g - colorA.g) * t),
            b: Math.round(colorA.b + (colorB.b - colorA.b) * t),
        };
    },
    render: (ctx, params) => {
        const leds = new Map<number, RGB>();
        for (let y = 0; y < ctx.height; y++) {
            for (let x = 0; x < ctx.width; x++) {
                const idx = globalToLed(ctx.panels, x, y);
                if (idx !== null) {
                    leds.set(idx, gradientPattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
