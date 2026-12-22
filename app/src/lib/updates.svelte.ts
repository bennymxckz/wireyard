import { getVersion } from '@tauri-apps/api/app';
import { openUrl } from '@tauri-apps/plugin-opener';
import { settings } from './settings.svelte';

const LATEST = 'https://api.github.com/repos/bennymxckz/wireyard/releases/latest';
const DOWNLOAD = 'https://github.com/bennymxckz/wireyard/releases/latest';

const KEY = 'wireyard.updates';
const DAY = 24 * 60 * 60 * 1000;

interface Check {
    /** When GitHub was last asked, in milliseconds since 1970. */
    at: number;
    latest: string;
}

function lastCheck(): Check | undefined {
    try {
        return JSON.parse(localStorage.getItem(KEY) ?? '') as Check;
    } catch {
        return undefined;
    }
}

/** Whether version `a` comes after version `b`, both written like `0.3.0`. */
function newer(a: string, b: string): boolean {
    return a.localeCompare(b, 'en', { numeric: true }) > 0;
}

/** Tells the user about new versions. It never downloads or installs anything. */
class Updates {
    current = $state('');
    private latest = $state('');

    /** The version to update to, if there is a newer one. */
    available = $derived(
        settings.checkUpdates && this.current && newer(this.latest, this.current)
            ? this.latest
            : undefined,
    );

    async start() {
        this.current = await getVersion();
        await this.check();
    }

    /** Asks GitHub for the latest version, at most once a day. */
    async check() {
        if (!settings.checkUpdates) return;
        const last = lastCheck();
        if (last && Date.now() - last.at < DAY) {
            this.latest = last.latest;
            return;
        }
        try {
            const response = await fetch(LATEST);
            if (!response.ok) return;
            const release: { tag_name: string } = await response.json();
            this.latest = release.tag_name.replace(/^v/, '');
            localStorage.setItem(KEY, JSON.stringify({ at: Date.now(), latest: this.latest }));
        } catch {
            // Offline. The next start tries again.
        }
    }

    download() {
        return openUrl(DOWNLOAD);
    }
}

export const updates = new Updates();
