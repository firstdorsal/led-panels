import { useState, useCallback } from 'react';
import { type PanelConfig, type DisplayConfig, generateId } from '@/lib/types';
import { type Rotation, type LayoutType, nextRotation, getRotatedDimensions } from '@/lib/layouts';

const STORAGE_KEY = 'panels-config';

// Load config from localStorage
const loadConfig = (): DisplayConfig => {
    try {
        const stored = localStorage.getItem(STORAGE_KEY);
        if (stored) {
            return JSON.parse(stored);
        }
    } catch (e) {
        console.error('Failed to load config:', e);
    }
    return { panels: [] };
};

// Save config to localStorage
const saveConfig = (config: DisplayConfig): void => {
    try {
        localStorage.setItem(STORAGE_KEY, JSON.stringify(config));
    } catch (e) {
        console.error('Failed to save config:', e);
    }
};

export const usePanelConfig = () => {
    const [config, setConfig] = useState<DisplayConfig>(loadConfig);

    // Add a new panel
    const addPanel = useCallback((xOffset = 0, yOffset = 0, layout: LayoutType = 'hoibe') => {
        setConfig((prev) => {
            const newConfig = {
                ...prev,
                panels: [
                    ...prev.panels,
                    {
                        id: generateId(),
                        xOffset,
                        yOffset,
                        rotation: 'R0' as Rotation,
                        layout,
                    },
                ],
            };
            saveConfig(newConfig);
            return newConfig;
        });
    }, []);

    // Remove a panel by ID
    const removePanel = useCallback((id: string) => {
        setConfig((prev) => {
            const newConfig = {
                ...prev,
                panels: prev.panels.filter((p) => p.id !== id),
            };
            saveConfig(newConfig);
            return newConfig;
        });
    }, []);

    // Update a panel's position
    const movePanel = useCallback((id: string, xOffset: number, yOffset: number) => {
        setConfig((prev) => {
            const newConfig = {
                ...prev,
                panels: prev.panels.map((p) => (p.id === id ? { ...p, xOffset, yOffset } : p)),
            };
            saveConfig(newConfig);
            return newConfig;
        });
    }, []);

    // Rotate a panel
    const rotatePanel = useCallback((id: string) => {
        setConfig((prev) => {
            const newConfig = {
                ...prev,
                panels: prev.panels.map((p) =>
                    p.id === id ? { ...p, rotation: nextRotation(p.rotation) } : p
                ),
            };
            saveConfig(newConfig);
            return newConfig;
        });
    }, []);

    // Reorder panels (for chain order)
    const reorderPanels = useCallback((fromIndex: number, toIndex: number) => {
        setConfig((prev) => {
            const panels = [...prev.panels];
            const [removed] = panels.splice(fromIndex, 1);
            panels.splice(toIndex, 0, removed);
            const newConfig = { ...prev, panels };
            saveConfig(newConfig);
            return newConfig;
        });
    }, []);

    // Calculate display dimensions
    const getDimensions = useCallback(() => {
        if (config.panels.length === 0) {
            return { width: 0, height: 0 };
        }

        let maxX = 0;
        let maxY = 0;

        for (const panel of config.panels) {
            const dims = getRotatedDimensions(panel.layout, panel.rotation);
            maxX = Math.max(maxX, panel.xOffset + dims.width);
            maxY = Math.max(maxY, panel.yOffset + dims.height);
        }

        return { width: maxX, height: maxY };
    }, [config.panels]);

    // Get total LED count
    const getTotalLeds = useCallback(() => {
        return config.panels.length * 100; // Each panel has 100 LEDs
    }, [config.panels.length]);

    // Clear all panels
    const clearPanels = useCallback(() => {
        const newConfig = { panels: [] };
        saveConfig(newConfig);
        setConfig(newConfig);
    }, []);

    return {
        config,
        panels: config.panels,
        addPanel,
        removePanel,
        movePanel,
        rotatePanel,
        reorderPanels,
        getDimensions,
        getTotalLeds,
        clearPanels,
    };
};
