const REPLY = /\x1b[\]P_^X][\s\S]*?(?:\x07|\x1b\\|$)/g;

export const withoutReplies = (data: string) => data.replace(REPLY, '');
