// Downloads the game's item icons and writes them to public/parts as 128 px WebP.
// Run it when parts are added to the catalog: `npm run icons`.

import { mkdir, writeFile } from 'node:fs/promises';
import sharp from 'sharp';

const shortnames = {
    test_generator: 'electric.generator.small',
    solar_panel: 'electric.solarpanel.large',
    wind_turbine: 'generator.wind.scrap',
    small_battery: 'electric.battery.rechargable.small',
    medium_battery: 'electric.battery.rechargable.medium',
    large_battery: 'electric.battery.rechargable.large',
    splitter: 'electric.splitter',
    branch: 'electrical.branch',
    root_combiner: 'electrical.combiner',
    switch: 'electric.switch',
    smart_switch: 'smart.switch',
    blocker: 'electric.blocker',
    and_switch: 'electric.andswitch',
    or_switch: 'electric.orswitch',
    xor_switch: 'electric.xorswitch',
    memory_cell: 'electrical.memorycell',
    button: 'electric.button',
    simple_light: 'electric.simplelight',
    flasher_light: 'electric.flasherlight',
    siren_light: 'electric.sirenlight',
    industrial_light: 'industrial.wall.light',
    fluorescent_light: 'electric.fluorescentlight',
    table_lamp: 'electric.tablelight',
    ceiling_light: 'ceilinglight',
    ceiling_fluorescent: 'electric.fluorescentlight.ceiling',
    neon_sign_small: 'sign.neon.125x125',
    chandelier: 'electric.chandelier',
    neon_sign_medium: 'sign.neon.125x215',
    neon_sign_medium_animated: 'sign.neon.125x215.animated',
    neon_sign_large: 'sign.neon.xl',
    neon_sign_large_animated: 'sign.neon.xl.animated',
    deluxe_christmas_lights: 'xmas.lightstring.advanced',
    fairy_lights: 'electric.fairylights',
    spot_light: 'electric.spotlight',
    search_light: 'searchlight',
    igniter: 'electric.igniter',
    electric_heater: 'electric.heater',
    electric_furnace: 'electric.furnace',
    cctv_camera: 'cctv.camera',
    ptz_cctv_camera: 'ptz.cctv.camera',
    computer_station: 'computerstation',
    audio_alarm: 'electric.audioalarm',
    smart_alarm: 'smart.alarm',
    door_controller: 'electric.doorcontroller',
    elevator: 'elevator',
    modular_car_lift: 'modularcarlift',
    powered_water_purifier: 'powered.water.purifier',
    industrial_conveyor: 'industrial.conveyor',
    industrial_crafter: 'industrial.crafter',
    water_pump: 'waterpump',
    fluid_switch: 'fluid.switch',
    storage_adaptor: 'storageadaptor',
    wall_cabinet: 'electric.wallcabinet',
    weapon_rack: 'gunrack.horizontal',
    fridge: 'fridge',
    mini_fridge: 'mini fridge',
    vending_machine: 'vending.machine',
    small_generator: 'electric.fuelgenerator.small',
    water_wheel: 'generator.water',
    timer: 'electric.timer',
    counter: 'electric.counter',
    rand_switch: 'electric.random.switch',
    auto_turret: 'autoturret',
    sam_site: 'samsite',
    seismic_sensor: 'electric.seismicsensor',
    laser_detector: 'electric.laserdetector',
    hbhf_sensor: 'electric.hbhfsensor',
    pressure_pad: 'electric.pressurepad',
    storage_monitor: 'storage.monitor',
    reactive_target: 'target.reactive',
    digital_clock: 'electric.digitalclock',
    rf_broadcaster: 'electric.rf.broadcaster',
    rf_receiver: 'electric.rf.receiver',
    bulb_string_lights: 'electric.bulbstringlights',
    tripod_spot_light: 'electric.spotlight.tripod',
    twitch_neon_sign: 'neonsigntr',
    laser_light: 'laserlight',
    sound_light: 'soundlight',
    boom_box: 'boombox',
    connected_speaker: 'connected.speaker',
    telephone: 'telephone',
    microphone_stand: 'microphonestand',
    tesla_coil: 'electric.teslacoil',
    hopper: 'hopper',
    strobe_light: 'strobelight',
    snow_machine: 'snowmachine',
    fogger: 'fogmachine',
    cable_tunnel: 'electric.cabletunnel',
    jukebox: 'jukebox',
    disco_ball: 'discoball',
    disco_floor: 'discofloor',
    spooky_speaker: 'spookyspeaker',
    light_up_frame: 'lightup.large',
    shutter_frame: 'scrapframe.large',
    ice_sculpture: 'sculpture.ice',
    biofuel_generator: 'generator.biofuel',
    paintable_reactive_target: 'paintabletarget.reactive',
};

const out = new URL('../public/parts/', import.meta.url);
await mkdir(out, { recursive: true });

let failed = 0;
for (const [kind, shortname] of Object.entries(shortnames)) {
    const url = `https://files.facepunch.com/rust/item/${encodeURIComponent(shortname)}`;
    let response = await fetch(`${url}_256.png`);
    if (!response.ok) response = await fetch(`${url}_512.png`);
    if (!response.ok) {
        console.error(`${kind}: no icon at ${url}_256.png or _512.png`);
        failed++;
        continue;
    }
    const png = Buffer.from(await response.arrayBuffer());
    const webp = await sharp(png).resize(128, 128).webp({ quality: 82, effort: 6 }).toBuffer();
    await writeFile(new URL(`${kind}.webp`, out), webp);
    console.log(`${kind}: ${(webp.length / 1024).toFixed(1)} KB`);
}
process.exitCode = failed ? 1 : 0;
