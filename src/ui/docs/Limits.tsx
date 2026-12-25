import { formatBytes } from '../../core/format';
import { LIMITS } from '../../core/limits';
import { DEFAULT_SETTINGS } from '../../core/problem';
import { Row, Table } from './parts';

const number = (n: number) => n.toLocaleString('en-US');

export function Limits() {
  return (
    <>
      <p>You set the time and memory limits for each problem in Settings. The rest are fixed.</p>
      <Table head={['What', 'Limit']}>
        <Row name="Time limit">{LIMITS.minTimeMs} to {number(LIMITS.maxTimeMs)} ms. It starts at {number(DEFAULT_SETTINGS.timeLimitMs)} ms.</Row>
        <Row name="Memory limit">{LIMITS.minMemoryMb} to {number(LIMITS.maxMemoryMb)} MB. It starts at {DEFAULT_SETTINGS.memoryLimitMb} MB.</Row>
        <Row name="Stack">A quarter of the memory limit, up to {LIMITS.maxStackMb} MB. It comes on top of the limit, and the memory shown on a case leaves it out.</Row>
        <Row name="Cases">{LIMITS.maxCases}, with up to {formatBytes(LIMITS.caseChars)} in each input and each expected output</Row>
        <Row name="A case’s text box">{number(LIMITS.boxLines)} lines or {formatBytes(LIMITS.boxChars)}. A longer text shows its first lines, and <b>Open in editor</b> shows all of it.</Row>
        <Row name="Files">{LIMITS.maxFiles}, up to {formatBytes(LIMITS.fileChars)} each and {formatBytes(LIMITS.totalFileChars)} in all</Row>
        <Row name="A problem file">{formatBytes(LIMITS.problemFileBytes)}. Only very large cases come near it.</Row>
        <Row name="Output of a program">{formatBytes(LIMITS.outputBytes)}. A case shows the first {formatBytes(LIMITS.shownStdoutChars)} of it.</Row>
        <Row name="One run">No new case starts after {LIMITS.runBudgetMs / 60_000} minutes</Row>
      </Table>
    </>
  );
}
