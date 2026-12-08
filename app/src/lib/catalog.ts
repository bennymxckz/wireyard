import { invoke } from '@tauri-apps/api/core';

export type Category = 'source' | 'distribution' | 'consumer';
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

/** The value a new part starts with. Params without a default start at their maximum. */
export function initialValue(param: ParamSpec): number {
    return param.default ?? param.max ?? param.min ?? 0;
}
