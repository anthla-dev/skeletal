export const dim = (text: string) => `\x1b[90m${text}\x1b[0m`;
export const red = (text: string) => `\x1b[31m${text}\x1b[0m`;

export const withoutColors = (text: string) => text.replace(/\x1b\[[\d;]*[Km]/g, '');
