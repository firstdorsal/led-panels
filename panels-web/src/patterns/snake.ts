import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { globalToLed } from './utils';

export const snakePattern: Pattern = {
    name: 'Snake',
    getColorAt: (ctx: PatternContext, params: Record<string, unknown>, x: number, y: number): RGB => {
        const color = (params.color as RGB) || { r: 0, g: 255, b: 0 };
        const speed = 50;
        const snakeLength = 8;
        const totalCells = ctx.width * ctx.height;
        const headPos = Math.floor(ctx.time / speed) % totalCells;

        // Convert linear position to serpentine coordinates
        const posToCoord = (pos: number): [number, number] => {
            const row = Math.floor(pos / ctx.width);
            const col = pos % ctx.width;
            const px = row % 2 === 0 ? col : ctx.width - 1 - col;
            return [px, row % ctx.height];
        };

        // Check if current pixel is part of snake
        for (let i = 0; i < snakeLength; i++) {
            const pos = (headPos - i + totalCells) % totalCells;
            const [sx, sy] = posToCoord(pos);
            if (x === sx && y === sy) {
                const brightness = 1 - (i / snakeLength) * 0.7;
                return {
                    r: Math.round(color.r * brightness),
                    g: Math.round(color.g * brightness),
                    b: Math.round(color.b * brightness),
                };
            }
        }
        return { r: 0, g: 0, b: 0 };
    },
    render: (ctx, params) => {
        const leds = new Map<number, RGB>();
        for (let y = 0; y < ctx.height; y++) {
            for (let x = 0; x < ctx.width; x++) {
                const idx = globalToLed(ctx.panels, x, y);
                if (idx !== null) {
                    leds.set(idx, snakePattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
