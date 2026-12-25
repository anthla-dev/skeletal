import { submitUrl } from '../core/codeforces';
import { SOURCE } from '../core/files';
import { IMPORT_HASH, readImportHash } from '../core/import-link';
import { includedFiles } from '../core/includes';
import { PROBLEM_FILE_ENDING } from '../core/problem-file';
import type { Statement } from '../core/statement';
import { pickFile } from '../services/pick-file';
import type { Workspace } from '../services/workspace';

const DRAWN_MS = 200;
const UNREADABLE_LINK = 'This link should bring a problem from Codeforces, but Skeletal can’t read it. Open Import and paste the text of the problem’s page instead.';

const say = (message: string | null) => {
  if (message) alert(message);
};

function bring(workspace: Workspace, statement: Statement, keepCode = false): string | null {
  const notes = workspace.importProblem(statement, keepCode);
  return notes.length ? `Imported ${statement.name || 'the samples'}.\n\n${notes.join('\n')}` : null;
}

export const importProblem = (workspace: Workspace, statement: Statement, keepCode: boolean) => say(bring(workspace, statement, keepCode));

export function importFromAddress(workspace: Workspace) {
  if (!location.hash.startsWith(IMPORT_HASH)) return;
  const statement = readImportHash(location.hash);
  history.replaceState(null, '', location.pathname + location.search);
  const message = statement ? bring(workspace, statement) : UNREADABLE_LINK;
  setTimeout(() => say(message), DRAWN_MS);
}

export const openProblem = (workspace: Workspace) =>
  pickFile(`${PROBLEM_FILE_ENDING},.json,application/json`, (file) => void workspace.openProblem(file).then(say));

export const downloadProblem = (workspace: Workspace) => say(workspace.downloadProblem());

export async function submit(workspace: Workspace) {
  const { url, source, files } = workspace.problem.get();
  const page = url && submitUrl(url);
  if (!page) return;
  const included = Object.keys(includedFiles(source, files));
  if (included.length && !confirm(`${SOURCE} includes ${included.join(' and ')}, which Codeforces doesn’t have, so it won’t compile there. Copy ${SOURCE} anyway?`)) return;
  try {
    await navigator.clipboard.writeText(source);
  } catch {
    say(`Your browser didn’t let Skeletal copy your code. Press Download .cpp instead, and pick that file on the submit page: ${page}`);
    return;
  }
  open(page, '_blank', 'noopener');
}

export function bringBack(workspace: Workspace) {
  const name = workspace.previous.get()?.problem.name.trim();
  if (workspace.hasWork() && !confirm(`Bring back ${name || 'the problem you had before'}? This clears the problem you have open now.`)) return;
  workspace.bringBackPrevious();
}
