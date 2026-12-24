const REVOKE_AFTER_MS = 1000;

export function downloadFile(fileName: string, contents: Blob) {
  const url = URL.createObjectURL(contents);
  const a = document.createElement('a');
  a.href = url;
  a.download = fileName;
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), REVOKE_AFTER_MS);
}
