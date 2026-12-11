import { invoke } from '@tauri-apps/api/core';

export type Category = 'source' | 'distribution' | 'logic' | 'consumer';
export type Confidence = 'verified' | 'sourced' | 'unverified';

export interface ParamSpec {
    default: number | null;
    min: number | null;
    max: number | null;
}

export interface PartInfo {
    kind: string;
    name: string;
    category: Category;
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

/** The value a new part starts with. Params without a default start at their maximum. */
export function initialValue(param: ParamSpec): number {
    return param.default ?? param.max ?? param.min ?? 0;
}
