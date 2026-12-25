let picking: HTMLInputElement | null = null;

export function pickFile(accept: string, onPick: (file: File) => void) {
  const input = document.createElement('input');
  input.type = 'file';
  input.accept = accept;
  input.addEventListener('change', () => {
    const [file] = input.files ?? [];
    picking = null;
    if (file) onPick(file);
  });
  picking = input;
  picking.click();
}
