// LED panel layouts - ported from panels-client/src/lib.rs

export type Rotation = 'R0' | 'R1' | 'R2' | 'R3';

export type LayoutType = 'hoibe' | 'sangria';

// Hoibe layout: 10x10 grid, LED indices by [row][col]
export const HOIBE_LAYOUT: number[][] = [
    [9, 10, 25, 26, 27, 28, 29, 30, 31, 32],
    [8, 11, 24, 93, 92, 79, 78, 65, 64, 33],
    [7, 12, 23, 94, 91, 80, 77, 66, 63, 34],
    [6, 13, 22, 95, 90, 81, 76, 67, 62, 35],
    [5, 14, 21, 96, 89, 82, 75, 68, 61, 36],
    [4, 15, 20, 97, 88, 83, 74, 69, 60, 37],
    [3, 16, 19, 98, 87, 84, 73, 70, 59, 38],
    [2, 17, 18, 99, 86, 85, 72, 71, 58, 39],
    [1, 50, 51, 52, 53, 54, 55, 56, 57, 40],
    [0, 49, 48, 47, 46, 45, 44, 43, 42, 41],
];

// Sangria layout: 5x20 grid, LED indices by [row][col]
export const SANGRIA_LAYOUT: number[][] = [
    [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19],
    [49, 48, 47, 46, 45, 44, 43, 42, 41, 40, 39, 38, 37, 36, 35, 32, 31, 28, 27, 20],
    [50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 34, 33, 30, 29, 26, 21],
    [99, 96, 95, 92, 91, 88, 87, 84, 83, 80, 79, 76, 75, 64, 65, 66, 67, 68, 25, 22],
    [98, 97, 94, 93, 90, 89, 86, 85, 82, 81, 78, 77, 74, 73, 72, 71, 70, 69, 24, 23],
];

export interface LayoutInfo {
    width: number;
    height: number;
    data: number[][];
}

export const LAYOUTS: Record<LayoutType, LayoutInfo> = {
    hoibe: { width: 10, height: 10, data: HOIBE_LAYOUT },
    sangria: { width: 20, height: 5, data: SANGRIA_LAYOUT },
};

// Get LED index for a given (x, y) coordinate in a layout
export const getLayoutIndex = (layout: LayoutType, x: number, y: number): number | null => {
    const info = LAYOUTS[layout];
    if (y < 0 || y >= info.height || x < 0 || x >= info.width) {
        return null;
    }
    return info.data[y][x];
};

// Transform coordinates based on rotation
// Input: (x, y) in rotated space, panel size (assumes square)
// Output: (x, y) in physical panel space
export const transformCoords = (
    x: number,
    y: number,
    rotation: Rotation,
    size: number
): [number, number] => {
    const max = size - 1;
    switch (rotation) {
        case 'R0':
            return [x, y];
        case 'R1':
            return [max - y, x]; // 90 CCW
        case 'R2':
            return [max - x, max - y]; // 180
        case 'R3':
            return [y, max - x]; // 270 CCW (90 CW)
    }
};

// Get rotated panel dimensions
export const getRotatedDimensions = (
    layout: LayoutType,
    rotation: Rotation
): { width: number; height: number } => {
    const info = LAYOUTS[layout];
    if (rotation === 'R1' || rotation === 'R3') {
        return { width: info.height, height: info.width };
    }
    return { width: info.width, height: info.height };
};

// Rotate to next rotation (R0 -> R1 -> R2 -> R3 -> R0)
export const nextRotation = (rotation: Rotation): Rotation => {
    const order: Rotation[] = ['R0', 'R1', 'R2', 'R3'];
    const idx = order.indexOf(rotation);
    return order[(idx + 1) % 4];
};

// Rotation angle in degrees (for CSS transform)
export const rotationToDegrees = (rotation: Rotation): number => {
    switch (rotation) {
        case 'R0':
            return 0;
        case 'R1':
            return -90; // CCW
        case 'R2':
            return 180;
        case 'R3':
            return 90; // CW (same as -270)
    }
};
