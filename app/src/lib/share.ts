/** Where the web version is. */
const SITE = 'https://bennymxckz.github.io/wireyard/';

export function link(code: string): string {
    return `${SITE}#c=${code}`;
}

/** Finds the share code in a link, or in text that is only a code. */
export function findCode(text: string): string | undefined {
    return /(?:^|#c=)(wy\d+\.[\w-]+)$/.exec(text.trim())?.[1];
}
