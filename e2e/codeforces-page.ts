const sample = (input: string, output: string) => `
  <div class="input"><div class="title">Input<div class="input-output-copier" title="Copy">Copy</div></div><pre>${input}</pre></div>
  <div class="output"><div class="title">Output<div class="input-output-copier" title="Copy">Copy</div></div><pre>${output}</pre></div>`;

const statement = (title: string, body: string, samples: string) => `
  <div class="problem-statement">
    <div class="header">
      <div class="title">${title}</div>
      <div class="time-limit"><div class="property-title">time limit per test</div>1.5 seconds</div>
      <div class="memory-limit"><div class="property-title">memory limit per test</div>64 megabytes</div>
      <div class="input-file input-standard"><div class="property-title">input</div>standard input</div>
      <div class="output-file output-standard"><div class="property-title">output</div>standard output</div>
    </div>
    <div><p>${body}</p></div>
    <div class="input-specification"><div class="section-title">Input</div><p>The first line has <span class="MathJax">t</span>, the number of tests.</p></div>
    <div class="output-specification"><div class="section-title">Output</div><p>You can print each letter in any case (upper or lower).</p></div>
    <div class="sample-tests"><div class="section-title">Examples</div><div class="sample-test">${samples}</div></div>
    <div class="note"><div class="section-title">Note</div><p>In the first example, the answer is easy to see.</p></div>
  </div>`;

const page = (content: string) => `<!DOCTYPE html><html><head><title>Problem</title><link rel="icon" href="data:,"></head><body>
  <div id="header"><a href="/">Codeforces</a> <a href="/contests">Contests</a></div>
  <div id="sidebar"><p>Before contest: examples and a time limit</p></div>
  <div id="pageContent">${content}</div>
  <div id="footer"><a href="/">Codeforces</a> (c) Copyright 2010-2026 Mike Mirzayanov<br>The only programming contests Web 2.0 platform</div>
</body></html>`;

const lines = (...text: string[]) => text.map((line, i) => `<div class="test-example-line test-example-line-${i % 2 ? 'odd' : 'even'}">${line || '<br>'}</div>`).join('');

const WATERMELON = statement('A. Watermelon &amp; Co', 'Pete and Billy buy a watermelon.', sample('\n8<br>1 2<br>', '\nYES\n') + sample(lines('3', '', '  a &lt; b', '7'), '\nNO\n'));

export const PROBLEM_PAGE = page(WATERMELON);

export const CONTEST_PAGE = page(`${statement('A. First', '<br>'.repeat(200), sample('1', '1'))}${statement('B. Second', '<br>'.repeat(200), sample('2', '2'))}`);
