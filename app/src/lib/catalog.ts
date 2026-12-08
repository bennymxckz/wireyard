import { invoke } from '@tauri-apps/api/core';

export type Category = 'source' | 'distribution' | 'consumer';

export interface PartInfo {
    kind: string;
    name: string;
    category: Category;
    inputs: string[];
    outputs: string[];
    consumption: number;
}

export interface CatalogInfo {
    ruleset: string;
    parts: PartInfo[];
}

export function loadCatalog(): Promise<CatalogInfo> {
    return invoke<CatalogInfo>('catalog');
}
