import { invoke } from '$platform';

export type Category = 'source' | 'distribution' | 'logic' | 'consumer';
export type Confidence = 'verified' | 'sourced' | 'unverified';

export interface ParamSpec {
    default: number | null;
    min: number | null;
    max: number | null;
    /** One choice for each value from `min` to `max`. */
    choices?: { name: string; example?: string }[];
    /** What to do when building the part in game, with `{}` for the value. */
    instruction?: string;
}

export interface PartInfo {
    kind: string;
    name: string;
    category: Category;
    /** Left out of the parts list, but still in circuits that have it. */
    unlisted: boolean;
    inputs: string[];
    outputs: string[];
    consumption: number;
    params: Record<string, ParamSpec>;
    battery: { output: number; capacity: number } | null;
    control:
        | 'button'
        | 'switch'
        | 'shake'
        | 'detect'
        | 'stand'
        | 'change'
        | 'hit'
        | 'ring'
        | 'target'
        | null;
    confidence: Confidence;
    source: string | null;
    notes: string | null;
}

export interface CatalogInfo {
    ruleset: string;
    parts: PartInfo[];
}

export function loadCatalog(): Promise<CatalogInfo> {
    return invoke<CatalogInfo>('catalog');
}

/** Params that can only be 0 or 1 are shown as an on/off toggle. */
export function isToggle(param: ParamSpec): boolean {
    return param.min === 0 && param.max === 1;
}

/** The name of a param's value, for params that pick one of a few options. */
export function choiceName(param: ParamSpec | undefined, value: number): string | undefined {
    return param?.choices?.[value - (param.min ?? 0)]?.name;
}

/** The value a new part starts with. Params without a default start at their maximum. */
export function initialValue(param: ParamSpec): number {
    return param.default ?? param.max ?? param.min ?? 0;
}

/** Where a part's picture is. The web version may not be at the root of its site. */
export function picture(kind: string): string {
    return `${import.meta.env.BASE_URL}parts/${kind}.webp`;
}

/** How many there are of each kind of part, most first. */
export function countKinds(parts: { kind: string }[]): [string, number][] {
    const counts = new Map<string, number>();
    for (const { kind } of parts) counts.set(kind, (counts.get(kind) ?? 0) + 1);
    return [...counts].sort((a, b) => b[1] - a[1]);
}
