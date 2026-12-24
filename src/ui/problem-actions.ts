import { IMPORT_HASH, readImportHash } from '../core/import-link';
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

export function bringBack(workspace: Workspace) {
  const name = workspace.previous.get()?.problem.name.trim();
  if (workspace.hasWork() && !confirm(`Bring back ${name || 'the problem you had before'}? This clears the problem you have open now.`)) return;
  workspace.bringBackPrevious();
}
