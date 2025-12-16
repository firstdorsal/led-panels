import { useState, useRef, useMemo } from 'react';
import { type PanelConfig, type RGB } from '@/lib/types';
import { getRotatedDimensions, rotationToDegrees } from '@/lib/layouts';

interface PanelGridProps {
    panels: PanelConfig[];
    selectedId: string | null;
    onSelect: (id: string | null) => void;
    onRotate: (id: string) => void;
    onRemove: (id: string) => void;
    onMove: (id: string, x: number, y: number) => void;
    ledColors?: Map<number, RGB>; // LED index -> color
    getPreviewColor?: (x: number, y: number) => RGB | null; // For full-grid preview
    cellSize?: number;
    gridSize?: number;
}

// Get LED index for global coordinate
const globalToLedIndex = (
    panels: PanelConfig[],
    globalX: number,
    globalY: number
): number | null => {
    let ledOffset = 0;

    for (const panel of panels) {
        const dims = getRotatedDimensions(panel.layout, panel.rotation);

        if (
            globalX >= panel.xOffset &&
            globalX < panel.xOffset + dims.width &&
            globalY >= panel.yOffset &&
            globalY < panel.yOffset + dims.height
        ) {
            const localX = globalX - panel.xOffset;
            const localY = globalY - panel.yOffset;
            const localIdx = localY * dims.width + localX;
            return ledOffset + localIdx;
        }

        ledOffset += 100;
    }

    return null;
};

// Check if a global coordinate is within any panel
const isInPanel = (
    panels: PanelConfig[],
    globalX: number,
    globalY: number
): boolean => {
    for (const panel of panels) {
        const dims = getRotatedDimensions(panel.layout, panel.rotation);
        if (
            globalX >= panel.xOffset &&
            globalX < panel.xOffset + dims.width &&
            globalY >= panel.yOffset &&
            globalY < panel.yOffset + dims.height
        ) {
            return true;
        }
    }
    return false;
};

export const PanelGrid = ({
    panels,
    selectedId,
    onSelect,
    onRotate,
    onRemove,
    onMove,
    ledColors,
    getPreviewColor,
    cellSize = 16,
    gridSize = 25,
}: PanelGridProps) => {
    const [draggingId, setDraggingId] = useState<string | null>(null);
    const grabOffsetRef = useRef({ x: 0, y: 0 });
    const gridRef = useRef<HTMLDivElement>(null);

    const handleDragStart = (e: React.DragEvent, panel: PanelConfig) => {
        setDraggingId(panel.id);
        grabOffsetRef.current = {
            x: e.nativeEvent.offsetX,
            y: e.nativeEvent.offsetY,
        };
        // Set drag image to empty to hide default preview
        const emptyImg = new Image();
        emptyImg.src = 'data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7';
        e.dataTransfer.setDragImage(emptyImg, 0, 0);
        e.dataTransfer.setData('panel-id', panel.id);
    };

    const handleDrag = (e: React.DragEvent) => {
        if (!draggingId || !gridRef.current || e.clientX === 0) return;

        const rect = gridRef.current.getBoundingClientRect();
        const x = e.clientX - rect.left - grabOffsetRef.current.x;
        const y = e.clientY - rect.top - grabOffsetRef.current.y;

        const gridX = Math.max(0, Math.floor(x / cellSize));
        const gridY = Math.max(0, Math.floor(y / cellSize));

        onMove(draggingId, gridX, gridY);
    };

    const handleDragEnd = () => {
        setDraggingId(null);
    };

    const handleDragOver = (e: React.DragEvent) => {
        e.preventDefault();
    };

    const getPixelColor = (globalX: number, globalY: number): string | null => {
        if (!ledColors || ledColors.size === 0) return null;

        const ledIdx = globalToLedIndex(panels, globalX, globalY);
        if (ledIdx === null) return null;

        const color = ledColors.get(ledIdx);
        if (!color) return null;

        return `rgb(${color.r}, ${color.g}, ${color.b})`;
    };

    const hasColors = ledColors && ledColors.size > 0;
    const hasPreview = !!getPreviewColor;

    // Generate all grid cells
    const gridCells = useMemo(() => {
        const cells = [];
        for (let y = 0; y < gridSize; y++) {
            for (let x = 0; x < gridSize; x++) {
                const inPanel = isInPanel(panels, x, y);
                cells.push({ x, y, inPanel });
            }
        }
        return cells;
    }, [panels, gridSize]);

    return (
        <div
            ref={gridRef}
            className="relative bg-zinc-900 rounded-lg overflow-hidden"
            style={{
                width: gridSize * cellSize,
                height: gridSize * cellSize,
            }}
            onDragOver={handleDragOver}
            onClick={() => onSelect(null)}
        >
            {/* Unified LED grid */}
            <div
                className="absolute inset-0 grid"
                style={{
                    gridTemplateColumns: `repeat(${gridSize}, 1fr)`,
                    gridTemplateRows: `repeat(${gridSize}, 1fr)`,
                    gap: '1px',
                    padding: '1px',
                    backgroundColor: '#18181b',
                }}
            >
                {gridCells.map(({ x, y, inPanel }) => {
                    // Use preview color for entire grid when animating
                    let bgColor = '#09090b'; // default dark
                    if (hasPreview && getPreviewColor) {
                        const previewRgb = getPreviewColor(x, y);
                        if (previewRgb) {
                            bgColor = `rgb(${previewRgb.r}, ${previewRgb.g}, ${previewRgb.b})`;
                        }
                    } else if (inPanel) {
                        const pixelColor = getPixelColor(x, y);
                        bgColor = pixelColor || '#27272a';
                    }
                    return (
                        <div
                            key={`${y}-${x}`}
                            className="rounded-sm"
                            style={{ backgroundColor: bgColor }}
                        />
                    );
                })}
            </div>

            {/* Panel outlines and controls */}
            {panels.map((panel, index) => {
                const dims = getRotatedDimensions(panel.layout, panel.rotation);
                const isSelected = panel.id === selectedId;
                const isDragging = panel.id === draggingId;

                return (
                    <div
                        key={panel.id}
                        draggable
                        onDragStart={(e) => handleDragStart(e, panel)}
                        onDrag={handleDrag}
                        onDragEnd={handleDragEnd}
                        onClick={(e) => {
                            e.stopPropagation();
                            onSelect(panel.id);
                        }}
                        className={`absolute cursor-move border-2 ${
                            isSelected
                                ? 'border-blue-500 z-10'
                                : 'border-zinc-500 hover:border-blue-400'
                        } ${isDragging ? 'opacity-80' : ''}`}
                        style={{
                            left: panel.xOffset * cellSize,
                            top: panel.yOffset * cellSize,
                            width: dims.width * cellSize,
                            height: dims.height * cellSize,
                            borderRadius: '4px',
                        }}
                    >
                        {/* Center overlay with info (only when no animation) */}
                        {!hasColors && (
                            <div className="absolute inset-0 flex flex-col items-center justify-center gap-1">
                                <div className="text-xs font-mono text-zinc-300 bg-zinc-900/80 px-2 py-0.5 rounded">
                                    #{index + 1}
                                    {panel.rotation !== 'R0' && (
                                        <span className="text-zinc-400 ml-1">
                                            {rotationToDegrees(panel.rotation)}°
                                        </span>
                                    )}
                                </div>
                            </div>
                        )}

                        {/* Controls (shown when selected) */}
                        {isSelected && !isDragging && (
                            <div className="absolute inset-0 flex items-center justify-center">
                                <div className="flex gap-1 bg-zinc-900/80 p-1 rounded">
                                    <button
                                        onClick={(e) => {
                                            e.stopPropagation();
                                            onRotate(panel.id);
                                        }}
                                        className="px-2 py-1 bg-blue-600 hover:bg-blue-700 rounded text-xs"
                                        title="Rotate 90°"
                                    >
                                        ↻
                                    </button>
                                    <button
                                        onClick={(e) => {
                                            e.stopPropagation();
                                            onRemove(panel.id);
                                        }}
                                        className="px-2 py-1 bg-red-600 hover:bg-red-700 rounded text-xs"
                                        title="Remove"
                                    >
                                        ×
                                    </button>
                                </div>
                            </div>
                        )}
                    </div>
                );
            })}

            {/* Empty state */}
            {panels.length === 0 && (
                <div className="absolute inset-0 flex items-center justify-center text-zinc-500">
                    Click "Add Panel" to get started
                </div>
            )}
        </div>
    );
};
