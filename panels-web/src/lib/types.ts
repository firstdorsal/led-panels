// Core types for panel configuration

import type { LayoutType, Rotation } from './layouts';

export interface RGB {
    r: number;
    g: number;
    b: number;
}

export interface PanelConfig {
    id: string;
    xOffset: number; // Position in grid units
    yOffset: number;
    rotation: Rotation;
    layout: LayoutType;
}

export interface DisplayConfig {
    panels: PanelConfig[];
}

// Helper to generate unique IDs
export const generateId = (): string => {
    return Math.random().toString(36).substring(2, 9);
};

// Calculate display dimensions from panel configs
export const getDisplayDimensions = (
    panels: PanelConfig[],
    getRotatedDimensions: (layout: LayoutType, rotation: Rotation) => { width: number; height: number }
): { width: number; height: number } => {
    if (panels.length === 0) {
        return { width: 0, height: 0 };
    }

    let maxX = 0;
    let maxY = 0;

    for (const panel of panels) {
        const dims = getRotatedDimensions(panel.layout, panel.rotation);
        maxX = Math.max(maxX, panel.xOffset + dims.width);
        maxY = Math.max(maxY, panel.yOffset + dims.height);
    }

    return { width: maxX, height: maxY };
};

// Calculate total LED count
export const getTotalLedCount = (panels: PanelConfig[]): number => {
    return panels.reduce((sum, panel) => {
        // Hoibe = 100, Sangria = 100
        return sum + 100;
    }, 0);
};

// Convert hex color to RGB
export const hexToRgb = (hex: string): RGB => {
    const h = hex.replace('#', '');
    return {
        r: parseInt(h.substring(0, 2), 16),
        g: parseInt(h.substring(2, 4), 16),
        b: parseInt(h.substring(4, 6), 16),
    };
};

// Convert RGB to hex
export const rgbToHex = (rgb: RGB): string => {
    const toHex = (n: number) => n.toString(16).padStart(2, '0');
    return `#${toHex(rgb.r)}${toHex(rgb.g)}${toHex(rgb.b)}`;
};
