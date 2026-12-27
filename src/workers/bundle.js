const END_OF_INDEX = 10;

export function unbundle(bundle) {
  let at = bundle.indexOf(END_OF_INDEX) + 1;
  const index = JSON.parse(new TextDecoder().decode(bundle.subarray(0, at)));
  return index.map(([path, length]) => [path, bundle.subarray(at, at += length)]);
}
