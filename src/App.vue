<script setup lang="ts">
import { onMounted } from 'vue';
import { useSeparatorStore } from './stores/useSeparatorStore';
import { useJobStore } from './stores/useJobStore';
import { open as openDialog } from '@tauri-apps/plugin-dialog';

import FileUploader from './components/FileUploader.vue';
import JobProgress from './components/JobProgress.vue';
import StemMixer from './components/StemMixer.vue';

const { providers, activeProviderId, isLoading, fetchState } = useSeparatorStore();
const { activeJob, fetchJob, startJob, cancelJob, performExport, setupListeners } = useJobStore();

onMounted(async () => {
  await fetchState();
  await fetchJob();
  await setupListeners();
});

const handleFileSelected = (path: string) => {
  startJob(path);
};

const handleExport = async () => {
  const selectedDir = await openDialog({
    directory: true,
    multiple: false
  });
  if (selectedDir && typeof selectedDir === 'string') {
    await performExport(selectedDir);
    alert('Mock export complete to ' + selectedDir);
  }
};
</script>

<template>
  <main class="container">
    <h1>song4Stem Spleeter Edition</h1>
    <p>Phase 1: Workflow Shell</p>

    <!-- Provider Selection -->
    <div v-if="!isLoading" class="provider-info">
      Active Provider: <strong>{{ providers.find(p => p.id === activeProviderId)?.display_name }}</strong>
      <span class="badge">{{ providers.find(p => p.id === activeProviderId)?.readiness }}</span>
    </div>

    <!-- Upload or Mix depending on job state -->
    <div v-if="!activeJob || activeJob.state === 'Failed'">
      <FileUploader @file-selected="handleFileSelected" />
    </div>

    <!-- Job Progress -->
    <div v-if="activeJob && (activeJob.state === 'Queued' || activeJob.state === 'Running')">
      <JobProgress :job="activeJob" @cancel="cancelJob" />
    </div>
    <div v-else-if="activeJob && activeJob.state === 'Failed'">
      <JobProgress :job="activeJob" @cancel="cancelJob" />
    </div>

    <!-- Stem Mixer (Shown when completed) -->
    <div v-if="activeJob && activeJob.state === 'Completed' && activeJob.stems">
      <JobProgress :job="activeJob" @cancel="cancelJob" />
      <StemMixer :stems="activeJob.stems" @export="handleExport" />
      
      <div class="new-job-action">
        <button class="new-job-btn" @click="activeJob = null">Start New Job</button>
      </div>
    </div>
  </main>
</template>

<style scoped>
.container {
  margin: 0 auto;
  max-width: 800px;
  padding: 2rem;
  font-family: Inter, system-ui, sans-serif;
  color: #e0e0e0;
  background-color: #121212;
  min-height: 100vh;
}
h1 {
  text-align: left;
  background: -webkit-linear-gradient(45deg, #42d392, #647eff);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  margin-bottom: 0.2rem;
}
.provider-info {
  margin-top: 1rem;
  padding: 1rem;
  background-color: rgba(255, 255, 255, 0.05);
  border-radius: 8px;
}
.badge {
  display: inline-block;
  background-color: #42d392;
  color: #121212;
  padding: 0.1rem 0.5rem;
  border-radius: 4px;
  font-size: 0.8rem;
  font-weight: bold;
  margin-left: 0.5rem;
}
.new-job-action {
  margin-top: 2rem;
  text-align: center;
}
.new-job-btn {
  background-color: transparent;
  color: #e0e0e0;
  border: 1px solid #444;
  padding: 0.6rem 1.2rem;
  border-radius: 6px;
  cursor: pointer;
  transition: all 0.2s;
}
.new-job-btn:hover {
  background-color: #333;
}
</style>