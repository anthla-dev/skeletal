import { PROBLEM_FILE_ENDING } from '../core/problem-file';
import { pickFile } from '../services/pick-file';
import type { Workspace } from '../services/workspace';

const say = (message: string | null) => {
  if (message) alert(message);
};

export const openProblem = (workspace: Workspace) =>
  pickFile(`${PROBLEM_FILE_ENDING},.json,application/json`, (file) => void workspace.openProblem(file).then(say));

export const downloadProblem = (workspace: Workspace) => say(workspace.downloadProblem());

export function bringBack(workspace: Workspace) {
  const name = workspace.previous.get()?.problem.name.trim();
  if (workspace.hasWork() && !confirm(`Bring back ${name || 'the problem you had before'}? This clears the problem you have open now.`)) return;
  workspace.bringBackPrevious();
}
