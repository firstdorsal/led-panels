// Pattern type definitions

import type { RGB, PanelConfig } from '@/lib/types';

export interface PatternContext {
    panels: PanelConfig[];
    width: number;
    height: number;
    time: number; // milliseconds
}

export interface Pattern {
    name: string;
    // Get color at any grid position (x, y from bottom-left)
    getColorAt: (ctx: PatternContext, params: Record<string, unknown>, x: number, y: number) => RGB;
    // Render to LED map (uses getColorAt internally)
    render: (ctx: PatternContext, params: Record<string, unknown>) => Map<number, RGB>;
}

// Helper: HSV to RGB conversion
export const hsvToRgb = (h: number, s: number, v: number): RGB => {
    const c = v * s;
    const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
    const m = v - c;

    let r = 0, g = 0, b = 0;
    if (h < 60) { r = c; g = x; }
    else if (h < 120) { r = x; g = c; }
    else if (h < 180) { g = c; b = x; }
    else if (h < 240) { g = x; b = c; }
    else if (h < 300) { r = x; b = c; }
    else { r = c; b = x; }

    return {
        r: Math.round((r + m) * 255),
        g: Math.round((g + m) * 255),
        b: Math.round((b + m) * 255),
    };
};

// Hash function for pseudo-random values
export const hash = (x: number, y: number, seed: number): number => {
    const n = Math.sin(x * 12.9898 + y * 78.233 + seed) * 43758.5453;
    return n - Math.floor(n);
};

export const hashSingle = (n: number): number => {
    const x = Math.sin(n * 12.9898) * 43758.5453;
    return x - Math.floor(x);
};
