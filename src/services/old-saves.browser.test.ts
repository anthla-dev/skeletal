import { afterEach, describe, expect, it, vi } from 'vitest';
import { deleteOldSaves } from './old-saves';

const createDatabase = (name: string) => new Promise<void>((resolve, reject) => {
  const request = indexedDB.open(name, 1);
  request.onsuccess = () => {
    request.result.close();
    resolve();
  };
  request.onerror = () => reject(request.error);
});

describe('what earlier versions saved', () => {
  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('is deleted, from localStorage and from every database', async () => {
    localStorage.setItem('skeletal.settings', '{}');
    await createDatabase('skeletal-workspace');
    await createDatabase('skeletal-linux');
    await deleteOldSaves();
    expect(localStorage).toHaveLength(0);
    await expect.poll(() => indexedDB.databases()).toEqual([]);
  });

  it('is no problem when the browser blocks storage', async () => {
    vi.spyOn(Storage.prototype, 'clear').mockImplementation(() => {
      throw new DOMException('Access is denied', 'SecurityError');
    });
    await expect(deleteOldSaves()).resolves.toBeUndefined();
  });
});
