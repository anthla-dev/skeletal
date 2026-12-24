const PATTERNS = {
  directive: /#\w+/,
  string: /"(?:\\.|[^"\\\n])*"|(?<=#include )<[^>\n]+>/,
  control: /\b(?:if|else|for|while|return|break|using)\b/,
  keyword: /\b(?:namespace|int|long|void|char|bool|auto|const)\b/,
  type: /\b(?:std|string|vector|map|set|mt19937|ifstream)\b/,
  number: /\b\d+\b/,
  call: /\b[a-z_]\w*(?=\()/,
  name: /\b[A-Za-z_]\w*/,
};

type TokenKind = keyof typeof PATTERNS;

const KINDS = Object.keys(PATTERNS) as TokenKind[];

const ANY = new RegExp(KINDS.map((kind) => `(?<${kind}>${PATTERNS[kind].source})`).join('|'), 'g');

export function cppTokens(code: string): { text: string; kind: TokenKind | null }[] {
  const tokens: { text: string; kind: TokenKind | null }[] = [];
  let end = 0;
  for (const match of code.matchAll(ANY)) {
    if (match.index > end) tokens.push({ text: code.slice(end, match.index), kind: null });
    tokens.push({ text: match[0], kind: KINDS.find((kind) => match.groups?.[kind] !== undefined) ?? null });
    end = match.index + match[0].length;
  }
  if (end < code.length) tokens.push({ text: code.slice(end), kind: null });
  return tokens;
}
