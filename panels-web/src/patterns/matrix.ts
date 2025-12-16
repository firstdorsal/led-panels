import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { hashSingle } from './types';
import { globalToLed } from './utils';

export const matrixPattern: Pattern = {
    name: 'Matrix',
    getColorAt: (ctx: PatternContext, params: Record<string, unknown>, x: number, y: number): RGB => {
        const color = (params.color as RGB) || { r: 0, g: 255, b: 0 };
        const size = 10;
        const speed = 300;
        const trailLength = 6;
        const fromBottom = ctx.height - 1 - y;

        // Only render in 10x10 area at bottom
        if (x >= size || fromBottom >= size) {
            return { r: 0, g: 0, b: 0 };
        }

        const colSeed = hashSingle(x * 100);
        const colOffset = Math.floor(colSeed * size * 2);
        const colSpeed = speed * (0.8 + colSeed * 0.4);
        const headPos = Math.floor(ctx.time / colSpeed + colOffset) % (size + trailLength);

        const fromTop = size - 1 - fromBottom;
        const distFromHead = headPos - fromTop;

        if (distFromHead >= 0 && distFromHead < trailLength) {
            const brightness = 1 - (distFromHead / trailLength);
            if (distFromHead === 0) {
                return { r: 200, g: 255, b: 200 };
            }
            return {
                r: Math.round(color.r * brightness * 0.3),
                g: Math.round(color.g * brightness),
                b: Math.round(color.b * brightness * 0.3),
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
                    leds.set(idx, matrixPattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
