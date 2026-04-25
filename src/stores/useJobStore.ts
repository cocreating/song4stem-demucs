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
      console.log('[JobStore] Starting job for:', filePath);
      activeJob.value = null;
      const job = await startSeparation(filePath);
      console.log('[JobStore] start_separation returned:', JSON.stringify(job));
      if (!activeJob.value || (activeJob.value as Job).state === 'Queued') {
        activeJob.value = job;
      }
    } catch (e) {
      console.error('[JobStore] Failed to start job:', e);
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
    console.log('[JobStore] Setting up event listeners...');
    
    await listen<Job>('job-progress', (event) => {
      console.log('[JobStore] Received job-progress:', JSON.stringify(event.payload));
      if (!activeJob.value || activeJob.value.id === event.payload.id) {
        activeJob.value = event.payload;
      }
    });

    await listen<Job>('job-completed', (event) => {
      console.log('[JobStore] Received job-completed:', JSON.stringify(event.payload));
      if (!activeJob.value || activeJob.value.id === event.payload.id) {
        activeJob.value = event.payload;
      }
    });

    await listen<Job>('job-failed', (event) => {
      console.log('[JobStore] Received job-failed:', JSON.stringify(event.payload));
      if (!activeJob.value || activeJob.value.id === event.payload.id) {
        activeJob.value = event.payload;
      }
    });
    
    console.log('[JobStore] Event listeners ready');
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
