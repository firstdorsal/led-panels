// Pattern utility functions

import type { PanelConfig } from '@/lib/types';
import {
    getLayoutIndex,
    transformCoords,
    getRotatedDimensions,
    LAYOUTS,
} from '@/lib/layouts';

// Convert global coords to LED index
export const globalToLed = (
    panels: PanelConfig[],
    globalX: number,
    globalY: number
): number | null => {
    let ledOffset = 0;

    for (const panel of panels) {
        const dims = getRotatedDimensions(panel.layout, panel.rotation);

        // Check if point is within this panel
        if (
            globalX >= panel.xOffset &&
            globalX < panel.xOffset + dims.width &&
            globalY >= panel.yOffset &&
            globalY < panel.yOffset + dims.height
        ) {
            const localX = globalX - panel.xOffset;
            const localY = globalY - panel.yOffset;

            // Transform based on rotation
            const layoutInfo = LAYOUTS[panel.layout];
            const [physX, physY] = transformCoords(
                localX,
                localY,
                panel.rotation,
                layoutInfo.width
            );

            const localIdx = getLayoutIndex(panel.layout, physX, physY);
            if (localIdx !== null) {
                return ledOffset + localIdx;
            }
        }

        ledOffset += 100; // Each panel has 100 LEDs
    }

    return null;
};
