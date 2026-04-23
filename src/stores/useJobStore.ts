import { ref } from 'vue';
import { listen } from '@tauri-apps/api/event';
import { getJob, startSeparation, cancelSeparation, exportStems } from '../services/tauri-client';
import type { Job } from '../types/models';

export function useJobStore() {
  const activeJob = ref<Job | null>(null);
  const isExporting = ref(false);

  const fetchJob = async () => {
    try {
      activeJob.value = await getJob();
    } catch (e) {
      console.error('Failed to fetch job', e);
    }
  };

  const startJob = async (filePath: string) => {
    try {
      activeJob.value = await startSeparation(filePath);
    } catch (e) {
      console.error('Failed to start job', e);
    }
  };

  const cancelJob = async () => {
    try {
      await cancelSeparation();
    } catch (e) {
      console.error('Failed to cancel job', e);
    }
  };

  const performExport = async (targetDir: string) => {
    isExporting.value = true;
    try {
      await exportStems(targetDir);
    } catch (e) {
      console.error('Failed to export stems', e);
    } finally {
      isExporting.value = false;
    }
  };

  const setupListeners = async () => {
    await listen<Job>('song4stem://job-progress', (event) => {
      if (activeJob.value && activeJob.value.id === event.payload.id) {
        activeJob.value = event.payload;
      }
    });

    await listen<Job>('song4stem://job-completed', (event) => {
      if (activeJob.value && activeJob.value.id === event.payload.id) {
        activeJob.value = event.payload;
      }
    });

    await listen<Job>('song4stem://job-failed', (event) => {
      if (activeJob.value && activeJob.value.id === event.payload.id) {
        activeJob.value = event.payload;
      }
    });
  };

  return {
    activeJob,
    isExporting,
    fetchJob,
    startJob,
    cancelJob,
    performExport,
    setupListeners
  };
}
