const COPIED_MS = 1500;
const REACHED_AT = 120;

const platform = navigator.userAgentData?.platform ?? navigator.platform;
if (/mac|iphone|ipad/i.test(platform)) {
  for (const key of document.querySelectorAll('[data-mac]')) {
    key.textContent = key.dataset.mac;
    key.hidden = false;
  }
}

for (const button of document.querySelectorAll('.docs-copy')) {
  button.addEventListener('click', async () => {
    await navigator.clipboard.writeText(button.closest('figure').querySelector('code').textContent);
    button.textContent = 'Copied';
    setTimeout(() => { button.textContent = 'Copy'; }, COPIED_MS);
  });
}

for (const link of document.querySelectorAll('a[href="/"]')) {
  link.addEventListener('click', (event) => {
    if (window.opener && !window.opener.closed) window.close();
    if (window.closed) event.preventDefault();
    else window.name = '';
  });
}

const page = document.documentElement;
const strip = document.querySelector('.docs-tabs');
const tabs = [...strip.children];
const sections = tabs.map((tab) => document.querySelector(tab.hash));
let current;

function follow() {
  const atEnd = page.scrollTop > 0 && page.scrollTop + page.clientHeight >= page.scrollHeight - 1;
  const reached = atEnd ? tabs.length - 1 : sections.findLastIndex((section) => section.getBoundingClientRect().top <= REACHED_AT);
  if (tabs[reached] === current) return;
  current?.removeAttribute('aria-current');
  current = tabs[reached];
  if (!current) return;
  current.setAttribute('aria-current', 'true');
  strip.scrollTo({ left: current.offsetLeft - (strip.clientWidth - current.offsetWidth) / 2 });
}

addEventListener('click', () => page.classList.add('docs-glides'), { once: true });
addEventListener('scroll', follow);
addEventListener('resize', follow);
follow();
