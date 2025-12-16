import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { globalToLed } from './utils';

export const chevronsPattern: Pattern = {
    name: 'Chevrons',
    getColorAt: (ctx: PatternContext, params: Record<string, unknown>, x: number, y: number): RGB => {
        const color = (params.color as RGB) || { r: 255, g: 0, b: 0 };
        const speed = 80;
        const centerX = Math.floor(ctx.width / 2);
        const centerY = Math.floor(ctx.height / 2);
        const progress = ((ctx.time / speed) % (centerX + 4)) / (centerX + 4);

        const leftPos = Math.floor(-4 + progress * (centerX + 4));
        const rightPos = Math.floor(ctx.width + 4 - progress * (centerX + 4));

        const dy = Math.abs(y - centerY);
        const leftChevronX = leftPos - dy;
        const rightChevronX = rightPos + dy;

        const isLeftChevron = x >= leftChevronX && x < leftChevronX + 2;
        const isRightChevron = x <= rightChevronX && x > rightChevronX - 2;

        if (isLeftChevron || isRightChevron) {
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
                    leds.set(idx, chevronsPattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
