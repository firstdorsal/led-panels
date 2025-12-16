// Pattern exports

export type { Pattern, PatternContext } from './types';
export { hsvToRgb, hash, hashSingle } from './types';
export { globalToLed } from './utils';

export { solidPattern } from './solid';
export { rainbowPattern } from './rainbow';
export { breathingPattern } from './breathing';
export { gradientPattern } from './gradient';
export { barPattern } from './bar';
export { chevronsPattern } from './chevrons';
export { snakePattern } from './snake';
export { musicPattern } from './music';
export { wavePattern } from './wave';
export { starsPattern } from './stars';
export { matrixPattern } from './matrix';
export { creeperPattern } from './creeper';

import { solidPattern } from './solid';
import { rainbowPattern } from './rainbow';
import { breathingPattern } from './breathing';
import { gradientPattern } from './gradient';
import { barPattern } from './bar';
import { chevronsPattern } from './chevrons';
import { snakePattern } from './snake';
import { musicPattern } from './music';
import { wavePattern } from './wave';
import { starsPattern } from './stars';
import { matrixPattern } from './matrix';
import { creeperPattern } from './creeper';
import type { Pattern } from './types';

export const PATTERNS: Pattern[] = [
    solidPattern,
    rainbowPattern,
    breathingPattern,
    gradientPattern,
    barPattern,
    chevronsPattern,
    snakePattern,
    musicPattern,
    wavePattern,
    starsPattern,
    matrixPattern,
    creeperPattern,
];
