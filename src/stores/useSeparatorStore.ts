import { ref } from 'vue';
import { listProviderState, getActiveProvider, setActiveProvider } from '../services/tauri-client';
import type { ProviderDescriptor } from '../types/models';

export function useSeparatorStore() {
  const providers = ref<ProviderDescriptor[]>([]);
  const activeProviderId = ref<string | null>(null);
  const isLoading = ref(true);

  const fetchState = async () => {
    isLoading.value = true;
    try {
      providers.value = await listProviderState();
      activeProviderId.value = await getActiveProvider();
    } catch (e) {
      console.error('Failed to fetch provider state', e);
    } finally {
      isLoading.value = false;
    }
  };

  const setProvider = async (id: string) => {
    try {
      await setActiveProvider(id);
      activeProviderId.value = id;
    } catch (e) {
      console.error('Failed to set provider', e);
    }
  };

  return {
    providers,
    activeProviderId,
    isLoading,
    fetchState,
    setProvider
  };
}
