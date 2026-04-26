<script setup lang="ts">
import { computed } from 'vue';
import type { Job } from '../types/models';

const props = defineProps<{
  job: Job | null;
}>();

const emit = defineEmits<{
  (e: 'cancel'): void
}>();

const progressValue = computed(() => {
  const job = props.job;
  if (!job) return 0;
  if (typeof job.progress_percent === 'number') {
    return Math.min(100, Math.max(0, job.progress_percent));
  }
  if (job.state === 'Completed') return 100;
  if (job.state === 'Running') return 5;
  return 0;
});

const progressText = computed(() => {
  const job = props.job;
  if (!job) return '';
  if (job.progress_message) return job.progress_message;
  if (job.state === 'Queued') return 'Queued';
  if (job.state === 'Running') return 'Separating stems';
  if (job.state === 'Completed') return 'Separation complete';
  return 'Separation failed';
});
</script>

<template>
  <div v-if="job" class="job-progress">
    <h3>Separating: {{ job.file_path.split(/[/\\]/).pop() }}</h3>
    <div class="status">
      Status: <span :class="job.state.toLowerCase()">{{ job.state }}</span>
    </div>

    <div class="progress-block">
      <div class="progress-meta">
        <span>{{ progressText }}</span>
        <strong>{{ Math.round(progressValue) }}%</strong>
      </div>
      <div
        class="progress-track"
        role="progressbar"
        :aria-valuenow="Math.round(progressValue)"
        aria-valuemin="0"
        aria-valuemax="100"
      >
        <div class="progress-fill" :style="{ width: `${progressValue}%` }"></div>
      </div>
    </div>

    <div v-if="job.error" class="error">
      Error: {{ job.error }}
    </div>
    
    <div class="actions" v-if="job.state === 'Queued' || job.state === 'Running'">
      <button class="cancel-btn" @click="emit('cancel')">Cancel Separation</button>
    </div>
  </div>
</template>

<style scoped>
.job-progress {
  background-color: #1e1e1e;
  border-radius: 12px;
  padding: 1.5rem;
  margin: 2rem 0;
  border: 1px solid #333;
}
.status {
  font-size: 1.1rem;
  margin: 1rem 0;
}
.progress-block {
  margin: 1rem 0 1.25rem;
}
.progress-meta {
  display: flex;
  justify-content: space-between;
  gap: 1rem;
  color: #cfcfcf;
  font-size: 0.95rem;
  margin-bottom: 0.5rem;
}
.progress-meta strong {
  color: #fff;
  font-variant-numeric: tabular-nums;
}
.progress-track {
  height: 12px;
  width: 100%;
  overflow: hidden;
  background-color: #111;
  border: 1px solid #333;
  border-radius: 6px;
}
.progress-fill {
  height: 100%;
  min-width: 0;
  background: linear-gradient(90deg, #42d392, #647eff);
  border-radius: 6px;
  transition: width 0.25s ease;
}
.running { color: #42d392; }
.completed { color: #647eff; }
.failed { color: #ff5c5c; }
.queued { color: #e0e0e0; }

.error {
  color: #ff5c5c;
  margin-bottom: 1rem;
}

.cancel-btn {
  background-color: transparent;
  color: #ff5c5c;
  border: 1px solid #ff5c5c;
  padding: 0.5rem 1rem;
  border-radius: 6px;
  cursor: pointer;
  transition: all 0.2s;
}
.cancel-btn:hover {
  background-color: rgba(255, 92, 92, 0.1);
}
</style>
