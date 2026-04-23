<script setup lang="ts">
import type { Job } from '../types/models';

defineProps<{
  job: Job | null;
}>();

const emit = defineEmits<{
  (e: 'cancel'): void
}>();
</script>

<template>
  <div v-if="job" class="job-progress">
    <h3>Separating: {{ job.file_path.split(/[/\\]/).pop() }}</h3>
    <div class="status">
      Status: <span :class="job.state.toLowerCase()">{{ job.state }}</span>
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
