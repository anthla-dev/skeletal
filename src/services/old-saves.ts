export async function deleteOldSaves() {
  try {
    localStorage.clear();
    for (const { name } of await indexedDB.databases()) {
      if (name) indexedDB.deleteDatabase(name);
    }
  } catch {
    return;
  }
}
