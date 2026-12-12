const memoryFallback = new Map<string, string>();

function isWebLocalStorageAvailable(): boolean {
  try {
    return typeof window !== 'undefined' && typeof window.localStorage !== 'undefined';
  } catch {
    return false;
  }
}

export async function getStoredItem(key: string): Promise<string | null> {
  if (isWebLocalStorageAvailable()) {
    return window.localStorage.getItem(key);
  }
  try {
    const SecureStore = require('expo-secure-store');
    if (SecureStore?.getItemAsync) {
      return await SecureStore.getItemAsync(key);
    }
  } catch {
    // Fallback for Node / Vitest or unsupported environments
  }
  return memoryFallback.get(key) ?? null;
}

export async function setStoredItem(key: string, value: string): Promise<void> {
  if (isWebLocalStorageAvailable()) {
    window.localStorage.setItem(key, value);
    return;
  }
  try {
    const SecureStore = require('expo-secure-store');
    if (SecureStore?.setItemAsync) {
      await SecureStore.setItemAsync(key, value);
      return;
    }
  } catch {
    // Fallback for Node / Vitest or unsupported environments
  }
  memoryFallback.set(key, value);
}
