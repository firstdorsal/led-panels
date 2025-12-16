import { useState, useRef, useEffect, useCallback } from 'react';
import {
    isWebSerialSupported,
    connectToPort,
    disconnectFromPort,
    sendCommand,
    autoConnect,
    type SerialConnection,
} from '@/lib/serial';
import { usePanelConfig } from '@/hooks/usePanelConfig';
import { PanelGrid } from '@/components/PanelGrid';
import { PATTERNS, type Pattern, type PatternContext } from '@/patterns';
import { hexToRgb, type RGB } from '@/lib/types';

export default function App() {
    const [connected, setConnected] = useState(false);
    const [status, setStatus] = useState('Disconnected');
    const [log, setLog] = useState<string[]>([]);
    const [selectedPanelId, setSelectedPanelId] = useState<string | null>(null);
    const [selectedPattern, setSelectedPattern] = useState<Pattern>(PATTERNS[0]);
    const [isAnimating, setIsAnimating] = useState(false);
    const [color, setColor] = useState('#ff0000');
    const [colorB, setColorB] = useState('#0000ff');
    const [ledColors, setLedColors] = useState<Map<number, RGB>>(new Map());
    const [animTime, setAnimTime] = useState<number>(0);
    const connRef = useRef<SerialConnection | null>(null);
    const animationRef = useRef<number | null>(null);
    const lastFrameRef = useRef<number>(0);
    const sendingRef = useRef<boolean>(false);

    const GRID_SIZE = 25;

    const {
        panels,
        addPanel,
        removePanel,
        movePanel,
        rotatePanel,
        getDimensions,
        getTotalLeds,
    } = usePanelConfig();

    const addLog = (msg: string) => {
        setLog((prev) => [...prev.slice(-50), `${new Date().toLocaleTimeString()}: ${msg}`]);
    };

    // Auto-reconnect on page load
    useEffect(() => {
        const tryAutoConnect = async () => {
            if (!isWebSerialSupported()) return;

            setStatus('Auto-connecting...');
            const conn = await autoConnect();

            if (conn) {
                try {
                    connRef.current = conn;
                    const response = await sendCommand(conn, 'PING');
                    if (response === 'PONG') {
                        setConnected(true);
                        setStatus('Connected');
                        addLog('Auto-connected - PING: PONG');

                        const totalLeds = getTotalLeds();
                        if (totalLeds > 0) {
                            await sendCommand(conn, `SETCOUNT ${totalLeds}`);
                            addLog(`Set LED count to ${totalLeds}`);
                        }
                        return;
                    }
                } catch (e) {
                    console.error('Auto-connect ping failed:', e);
                    await disconnectFromPort(conn);
                }
            }

            setStatus('Disconnected');
        };

        tryAutoConnect();
    }, []); // eslint-disable-line react-hooks/exhaustive-deps

    const handleConnect = async () => {
        if (!isWebSerialSupported()) {
            setStatus('WebSerial not supported - use Chrome/Edge');
            return;
        }

        try {
            setStatus('Connecting...');
            const conn = await connectToPort();
            connRef.current = conn;

            const response = await sendCommand(conn, 'PING');
            if (response === 'PONG') {
                setConnected(true);
                setStatus('Connected');
                addLog('Connected - PING: PONG');

                // Set LED count based on panels
                const totalLeds = getTotalLeds();
                if (totalLeds > 0) {
                    await sendCommand(conn, `SETCOUNT ${totalLeds}`);
                    addLog(`Set LED count to ${totalLeds}`);
                }
            }
        } catch (e) {
            setStatus(`Error: ${e instanceof Error ? e.message : 'Unknown error'}`);
            addLog(`Connection failed: ${e}`);
        }
    };

    const handleDisconnect = async () => {
        setIsAnimating(false);
        if (animationRef.current) {
            cancelAnimationFrame(animationRef.current);
        }
        if (connRef.current) {
            await disconnectFromPort(connRef.current);
            connRef.current = null;
            setConnected(false);
            setStatus('Disconnected');
            addLog('Disconnected');
        }
    };

    const sendFrame = useCallback(
        async (leds: Map<number, RGB>) => {
            if (!connRef.current || sendingRef.current) return;

            sendingRef.current = true;
            try {
                const totalLeds = getTotalLeds();
                // Build hex string for all LEDs
                let hexData = '';
                for (let i = 0; i < totalLeds; i++) {
                    const c = leds.get(i) || { r: 0, g: 0, b: 0 };
                    hexData += c.r.toString(16).padStart(2, '0');
                    hexData += c.g.toString(16).padStart(2, '0');
                    hexData += c.b.toString(16).padStart(2, '0');
                }
                // Send entire frame at once
                await sendCommand(connRef.current, `FRAME ${hexData}`);
            } catch (e) {
                console.error('Frame send error:', e);
            } finally {
                sendingRef.current = false;
            }
        },
        [getTotalLeds]
    );

    // Calculate preview color for any grid position (full-grid effect)
    const getPreviewColor = useCallback(
        (x: number, y: number): RGB | null => {
            if (!isAnimating) return null;

            const ctx: PatternContext = {
                panels,
                width: GRID_SIZE,
                height: GRID_SIZE,
                time: animTime,
            };

            const params: Record<string, unknown> = {
                color: hexToRgb(color),
                colorA: hexToRgb(color),
                colorB: hexToRgb(colorB),
            };

            return selectedPattern.getColorAt(ctx, params, x, y);
        },
        [isAnimating, selectedPattern, color, colorB, animTime, panels]
    );

    const runAnimation = useCallback(() => {
        if (!isAnimating) return;

        const dims = getDimensions();
        if (dims.width === 0 || dims.height === 0) return;

        const now = performance.now();
        const elapsed = now - lastFrameRef.current;

        // Limit to ~30 FPS for browser preview, ~20 FPS for serial
        const frameTime = connRef.current ? 50 : 33;
        if (elapsed < frameTime) {
            animationRef.current = requestAnimationFrame(runAnimation);
            return;
        }

        lastFrameRef.current = now;
        setAnimTime(now);

        const ctx: PatternContext = {
            panels,
            width: GRID_SIZE,
            height: GRID_SIZE,
            time: now,
        };

        const params: Record<string, unknown> = {
            color: hexToRgb(color),
            colorA: hexToRgb(color),
            colorB: hexToRgb(colorB),
            speed: 50,
        };

        const leds = selectedPattern.render(ctx, params);

        // Update browser preview
        setLedColors(new Map(leds));

        // Send to hardware if connected
        if (connRef.current) {
            sendFrame(leds);
        }

        animationRef.current = requestAnimationFrame(runAnimation);
    }, [isAnimating, panels, selectedPattern, color, colorB, getDimensions, sendFrame]);

    useEffect(() => {
        if (isAnimating) {
            lastFrameRef.current = performance.now();
            animationRef.current = requestAnimationFrame(runAnimation);
        }

        return () => {
            if (animationRef.current) {
                cancelAnimationFrame(animationRef.current);
            }
        };
    }, [isAnimating, runAnimation]);

    // Update LED count when panels change
    useEffect(() => {
        const updateLedCount = async () => {
            if (connRef.current && connected) {
                const totalLeds = getTotalLeds();
                if (totalLeds > 0) {
                    try {
                        await sendCommand(connRef.current, `SETCOUNT ${totalLeds}`);
                        addLog(`Updated LED count to ${totalLeds}`);
                    } catch (e) {
                        console.error('Failed to update LED count:', e);
                    }
                }
            }
        };
        updateLedCount();
    }, [panels.length, connected, getTotalLeds]);

    const handleClear = async () => {
        if (!connRef.current) return;
        try {
            await sendCommand(connRef.current, 'CLEAR');
            await sendCommand(connRef.current, 'SHOW');
            addLog('Cleared');
        } catch (e) {
            addLog(`Clear error: ${e}`);
        }
    };

    const dims = getDimensions();

    return (
        <div className="min-h-screen bg-zinc-900 text-white p-6">
            <div className="max-w-6xl mx-auto">
                <h1 className="text-2xl font-bold mb-6">LED Panel Controller</h1>

                <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
                    {/* Left column: Panel Grid */}
                    <div className="space-y-4">
                        <div className="flex items-center justify-between">
                            <h2 className="text-lg font-semibold">Panel Layout</h2>
                            <div className="text-sm text-zinc-400">
                                {panels.length} panel{panels.length !== 1 ? 's' : ''} •{' '}
                                {dims.width}x{dims.height} • {getTotalLeds()} LEDs
                            </div>
                        </div>

                        <div className="overflow-auto max-h-[450px] border border-zinc-700 rounded-lg">
                            <PanelGrid
                                panels={panels}
                                selectedId={selectedPanelId}
                                onSelect={setSelectedPanelId}
                                onRotate={rotatePanel}
                                onRemove={removePanel}
                                onMove={movePanel}
                                ledColors={ledColors}
                                getPreviewColor={getPreviewColor}
                            />
                        </div>

                        <div className="flex gap-2">
                            <button
                                onClick={() => addPanel(0, 0)}
                                className="px-4 py-2 bg-blue-600 hover:bg-blue-700 rounded"
                            >
                                Add Panel
                            </button>
                            <div className="text-xs text-zinc-500 flex items-center">
                                Drag to reposition • Click to select • Use buttons to rotate/remove
                            </div>
                        </div>

                        {/* Chain order list */}
                        {panels.length > 0 && (
                            <div className="bg-zinc-800 rounded p-3">
                                <h3 className="text-sm font-semibold text-zinc-400 mb-2">
                                    Chain Order (LED indices)
                                </h3>
                                <div className="space-y-1 text-sm font-mono">
                                    {panels.map((panel, i) => (
                                        <div key={panel.id} className="flex justify-between text-zinc-300">
                                            <span>
                                                #{i + 1} @ ({panel.xOffset}, {panel.yOffset}){' '}
                                                {panel.rotation !== 'R0' && `[${panel.rotation}]`}
                                            </span>
                                            <span className="text-zinc-500">
                                                LEDs {i * 100}-{(i + 1) * 100 - 1}
                                            </span>
                                        </div>
                                    ))}
                                </div>
                            </div>
                        )}
                    </div>

                    {/* Right column: Controls */}
                    <div className="space-y-4">
                        {/* Connection */}
                        <div className="bg-zinc-800 rounded p-4 space-y-3">
                            <div className="flex items-center gap-3">
                                <div
                                    className={`w-3 h-3 rounded-full ${
                                        connected ? 'bg-green-500' : 'bg-red-500'
                                    }`}
                                />
                                <span className="font-medium">{status}</span>
                            </div>
                            <div className="flex gap-2">
                                <button
                                    onClick={handleConnect}
                                    disabled={connected}
                                    className="px-4 py-2 bg-blue-600 hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed rounded"
                                >
                                    Connect
                                </button>
                                <button
                                    onClick={handleDisconnect}
                                    disabled={!connected}
                                    className="px-4 py-2 bg-zinc-700 hover:bg-zinc-600 disabled:opacity-50 disabled:cursor-not-allowed rounded"
                                >
                                    Disconnect
                                </button>
                            </div>
                        </div>

                        {/* Pattern selector */}
                        <div className="bg-zinc-800 rounded p-4 space-y-3">
                            <h3 className="font-medium">Pattern</h3>
                            <div className="flex flex-wrap gap-2">
                                {PATTERNS.map((pattern) => (
                                    <button
                                        key={pattern.name}
                                        onClick={() => setSelectedPattern(pattern)}
                                        className={`px-3 py-1.5 rounded text-sm ${
                                            selectedPattern.name === pattern.name
                                                ? 'bg-blue-600'
                                                : 'bg-zinc-700 hover:bg-zinc-600'
                                        }`}
                                    >
                                        {pattern.name}
                                    </button>
                                ))}
                            </div>

                            {/* Color pickers */}
                            <div className="flex gap-4 items-center">
                                <div className="flex items-center gap-2">
                                    <label className="text-sm text-zinc-400">Color</label>
                                    <input
                                        type="color"
                                        value={color}
                                        onChange={(e) => setColor(e.target.value)}
                                        className="w-10 h-8 rounded cursor-pointer"
                                    />
                                </div>
                                {selectedPattern.name === 'Gradient' && (
                                    <div className="flex items-center gap-2">
                                        <label className="text-sm text-zinc-400">Color B</label>
                                        <input
                                            type="color"
                                            value={colorB}
                                            onChange={(e) => setColorB(e.target.value)}
                                            className="w-10 h-8 rounded cursor-pointer"
                                        />
                                    </div>
                                )}
                            </div>

                            {/* Animation controls */}
                            <div className="flex gap-2">
                                <button
                                    onClick={() => {
                                        if (isAnimating) {
                                            setLedColors(new Map()); // Clear preview when stopping
                                        }
                                        setIsAnimating(!isAnimating);
                                    }}
                                    disabled={panels.length === 0}
                                    className={`px-4 py-2 rounded disabled:opacity-50 disabled:cursor-not-allowed ${
                                        isAnimating
                                            ? 'bg-red-600 hover:bg-red-700'
                                            : 'bg-green-600 hover:bg-green-700'
                                    }`}
                                >
                                    {isAnimating ? 'Stop' : 'Start'}
                                </button>
                                <button
                                    onClick={handleClear}
                                    disabled={!connected}
                                    className="px-4 py-2 bg-zinc-700 hover:bg-zinc-600 disabled:opacity-50 disabled:cursor-not-allowed rounded"
                                >
                                    Clear
                                </button>
                            </div>
                        </div>

                        {/* Log output */}
                        <div className="bg-zinc-800 rounded p-4">
                            <h3 className="font-medium mb-2">Log</h3>
                            <div className="bg-zinc-900 rounded p-2 h-40 overflow-y-auto font-mono text-xs">
                                {log.map((entry, i) => (
                                    <div key={i} className="text-zinc-400">
                                        {entry}
                                    </div>
                                ))}
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    );
}
