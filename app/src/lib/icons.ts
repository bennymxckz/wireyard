import type { Category, PartInfo } from './catalog';

// 24x24 stroke icons, drawn at stroke-width 1.5.
const paths = {
    sun: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
    wind: '<path d="M3 8h10a3 3 0 1 0-3-3M3 12h15a3 3 0 1 1-3 3M3 16h7"/>',
    generator: '<rect x="3" y="6" width="18" height="12" rx="2"/><path d="M13 8l-3 4h4l-3 4"/>',
    split: '<path d="M12 3v7M12 10L5 20M12 10l7 10M12 10v10"/>',
    branch: '<path d="M12 21V3M12 13c0-4 7-4 7-9"/>',
    combine: '<path d="M5 4c0 5 7 4 7 9v7M19 4c0 5-7 4-7 9"/>',
    bulb: '<path d="M9 18h6M10 21h4M12 3a6 6 0 0 0-4 10.5c.8.8 1 1.5 1 2.5h6c0-1 .2-1.7 1-2.5A6 6 0 0 0 12 3z"/>',
    flame: '<path d="M12 21c-4 0-6-2.7-6-6 0-4 4-6 3.5-11C13 6 18 9.5 18 15c0 3.3-2 6-6 6z"/>',
    conveyor: '<rect x="2" y="13" width="20" height="6" rx="3"/><path d="M8 9h8M13 6l3 3-3 3"/>',
    camera: '<path d="M3 7h12l4 3v4l-4 3H3z"/><path d="M19 10l2-1v6l-2-1"/>',
    alarm: '<path d="M6 16V11a6 6 0 0 1 12 0v5l2 2H4z"/><path d="M10 21h4"/>',
    water: '<path d="M12 3c3 4 6 7.5 6 11a6 6 0 0 1-12 0c0-3.5 3-7 6-11z"/>',
    box: '<rect x="4" y="5" width="16" height="14" rx="2"/><path d="M4 10h16M10 14h4"/>',
    plug: '<path d="M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4"/>',
    search: '<circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/>',
    play: '<path d="M7 5l12 7-12 7z" fill="currentColor"/>',
    pause: '<rect x="6" y="5" width="4" height="14" rx="1" fill="currentColor"/><rect x="14" y="5" width="4" height="14" rx="1" fill="currentColor"/>',
    step: '<path d="M6 5l9 7-9 7z" fill="currentColor"/><path d="M18 5v14"/>',
    file: '<path d="M6 3h8l4 4v14H6z"/><path d="M14 3v4h4M12 11v6M9 14h6"/>',
    folder: '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
    save: '<path d="M5 3h11l3 3v13a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M8 3v5h7V3M8 21v-7h8v7"/>',
    download: '<path d="M12 4v11M7 10.5l5 5 5-5M5 20h14"/>',
    undo: '<path d="M9 14L4 9l5-5"/><path d="M4 9h11a5 5 0 0 1 0 10h-3"/>',
    redo: '<path d="M15 14l5-5-5-5"/><path d="M20 9H9a5 5 0 0 0 0 10h3"/>',
    settings:
        '<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>',
    arrange:
        '<rect x="3" y="4" width="6" height="5" rx="1"/><rect x="15" y="4" width="6" height="5" rx="1"/><rect x="15" y="15" width="6" height="5" rx="1"/><path d="M9 6.5h6M12 6.5v11h3"/>',
    theme: '<circle cx="12" cy="12" r="8"/><path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor"/>',
    help: '<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 1 1 3.6 2.2c-.7.4-1.1.9-1.1 1.8M12 16.5v.01"/>',
    check: '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
    back: '<path d="M15 5l-7 7 7 7"/>',
    close: '<path d="M6 6l12 12M18 6L6 18"/>',
    plus: '<path d="M12 5v14M5 12h14"/>',
    logo: '<g transform="translate(-1.9 -.45) scale(.21)" stroke="none"><path d="M11.5 40a8.5 8.5 0 0 1 17 0v38a12.5 12.5 0 0 0 20.8 9.4 35 35 0 0 0 8.5 14.9A29.5 29.5 0 0 1 11.5 78z" fill="currentColor"/><path d="M53.5 58a8.5 8.5 0 0 1 17 0v20a12.5 12.5 0 0 0 25 0V54a8.5 8.5 0 0 1-8.5-8.5V32a5 5 0 0 1 4.5-5V15a4 4 0 0 1 8 0v12h9V15a4 4 0 0 1 8 0v12a5 5 0 0 1 4.5 5v13.5a8.5 8.5 0 0 1-8.5 8.5v24a29.5 29.5 0 0 1-59 0z" fill="var(--generated)"/></g>',
};

export type IconName = keyof typeof paths;

const byKind: Record<string, IconName> = {
    test_generator: 'generator',
    solar_panel: 'sun',
    wind_turbine: 'wind',
    splitter: 'split',
    branch: 'branch',
    root_combiner: 'combine',
    igniter: 'flame',
    electric_heater: 'flame',
    electric_furnace: 'flame',
    cctv_camera: 'camera',
    ptz_cctv_camera: 'camera',
    audio_alarm: 'alarm',
    smart_alarm: 'alarm',
    industrial_conveyor: 'conveyor',
    powered_water_purifier: 'water',
    water_pump: 'water',
    fluid_switch: 'water',
    storage_adaptor: 'box',
    wall_cabinet: 'box',
    weapon_rack: 'box',
    fridge: 'box',
    mini_fridge: 'box',
    vending_machine: 'box',
};

const byCategory: Record<Category, IconName> = {
    source: 'generator',
    distribution: 'split',
    logic: 'branch',
    consumer: 'plug',
};

export function partIcon(part: PartInfo): IconName {
    if (part.kind in byKind) return byKind[part.kind];
    if (/light|lamp|neon|chandelier|sign/.test(part.kind)) return 'bulb';
    return byCategory[part.category];
}

export function iconSvg(name: IconName): string {
    return paths[name];
}
