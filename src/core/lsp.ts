import { CLANGD_FOLDER } from '../engine/contract';
import { SOURCE } from './files';

export const CLANGD_URI = `file://${CLANGD_FOLDER}/${SOURCE}`;

interface LspPosition {
  line: number;
  character: number;
}

export interface LspRange {
  start: LspPosition;
  end: LspPosition;
}
