import type { RGB } from '@/lib/types';
import type { Pattern, PatternContext } from './types';
import { hash } from './types';
import { globalToLed } from './utils';

// Creeper face pattern (10x10)
// 2 = black (eyes/mouth), 0 = green
const FACE = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 2, 2, 0, 0, 2, 2, 0, 0],
    [0, 0, 2, 2, 0, 0, 2, 2, 0, 0],
    [0, 0, 0, 0, 2, 2, 0, 0, 0, 0],
    [0, 0, 0, 2, 2, 2, 2, 0, 0, 0],
    [0, 0, 0, 2, 2, 2, 2, 0, 0, 0],
    [0, 0, 0, 2, 0, 0, 2, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
];

const GREEN: RGB = { r: 0, g: 160, b: 0 };
const BLACK: RGB = { r: 0, g: 0, b: 0 };

export const creeperPattern: Pattern = {
    name: 'Creeper',
    getColorAt: (ctx: PatternContext, _params: Record<string, unknown>, x: number, y: number): RGB => {
        const size = 10;
        const fromBottom = ctx.height - 1 - y;

        // Only render in 10x10 area
        if (x >= size || fromBottom >= size) {
            return BLACK;
        }

        // Animation cycle: rise up, pause, explode, reset
        const cycleTime = 1500; // Fast cycle
        const phase = (ctx.time % cycleTime) / cycleTime;

        let yOffset: number;
        let exploding = false;
        let explodeProgress = 0;

        if (phase < 0.35) {
            // Rising phase (quick)
            yOffset = Math.floor((1 - phase / 0.35) * size);
        } else if (phase < 0.45) {
            // Brief pause at top
            yOffset = 0;
        } else {
            // Explode phase
            yOffset = 0;
            exploding = true;
            explodeProgress = (phase - 0.45) / 0.55;
        }

        const py = size - 1 - fromBottom;
        const faceY = py + yOffset;
        const faceX = x;

        if (exploding) {
            // Violent explosion effect
            const distFromCenter = Math.sqrt(Math.pow(x - 4.5, 2) + Math.pow(py - 4.5, 2));
            const explosionRadius = explodeProgress * 12; // Faster expansion

            // Initial white flash
            if (explodeProgress < 0.15) {
                const flashIntensity = 1 - (explodeProgress / 0.15);
                return {
                    r: 255,
                    g: Math.round(255 * flashIntensity),
                    b: Math.round(200 * flashIntensity),
                };
            } else if (distFromCenter < explosionRadius) {
                // Inside explosion - chaotic fire (faster chaos)
                const chaos = hash(x, py, Math.floor(ctx.time / 15));
                const fade = Math.max(0, 1 - explodeProgress * 1.5);

                if (chaos > 0.5) {
                    return {
                        r: Math.round(255 * fade),
                        g: Math.round(150 * fade * (1 - explodeProgress)),
                        b: 0,
                    };
                } else if (chaos > 0.2) {
                    return {
                        r: Math.round(255 * fade),
                        g: Math.round(80 * fade),
                        b: 0,
                    };
                } else {
                    return {
                        r: Math.round(180 * fade),
                        g: 0,
                        b: 0,
                    };
                }
            } else {
                return BLACK;
            }
        }

        // Normal face display
        if (faceX >= 0 && faceX < 10 && faceY >= 0 && faceY < 10) {
            const pixel = FACE[faceY][faceX];
            return pixel === 2 ? BLACK : GREEN;
        } else if (faceY >= 0 && faceY < 10) {
            return GREEN;
        }
        return BLACK;
    },
    render: (ctx, params) => {
        const leds = new Map<number, RGB>();
        for (let y = 0; y < ctx.height; y++) {
            for (let x = 0; x < ctx.width; x++) {
                const idx = globalToLed(ctx.panels, x, y);
                if (idx !== null) {
                    leds.set(idx, creeperPattern.getColorAt(ctx, params, x, y));
                }
            }
        }
        return leds;
    },
};
