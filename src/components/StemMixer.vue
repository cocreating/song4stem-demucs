<script setup lang="ts">
import type { StemTrack } from '../types/models';

defineProps<{
  stems: StemTrack[];
}>();

const emit = defineEmits<{
  (e: 'export'): void
}>();
</script>

<template>
  <div class="mixer">
    <h2>4-Stem Mixer Shell</h2>
    <div class="tracks">
      <div v-for="stem in stems" :key="stem.name" class="track">
        <div class="track-header">
          <span class="name">{{ stem.name.toUpperCase() }}</span>
          <div class="controls">
            <button class="mute-btn">M</button>
            <button class="solo-btn">S</button>
          </div>
        </div>
        <div class="volume">
          <input type="range" min="0" max="100" value="75" />
        </div>
      </div>
    </div>
    
    <div class="actions">
      <button class="export-btn" @click="emit('export')">Export Stems</button>
    </div>
  </div>
</template>

<style scoped>
.mixer {
  margin: 2rem 0;
  padding: 1.5rem;
  background-color: #181818;
  border-radius: 12px;
  border: 1px solid #333;
}
.tracks {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  margin-top: 1.5rem;
}
.track {
  display: flex;
  align-items: center;
  justify-content: space-between;
  background-color: #242424;
  padding: 1rem;
  border-radius: 8px;
}
.track-header {
  display: flex;
  align-items: center;
  gap: 1rem;
  width: 150px;
}
.name {
  font-weight: bold;
  color: #e0e0e0;
}
.controls button {
  background: #333;
  color: #ccc;
  border: none;
  padding: 0.3rem 0.5rem;
  border-radius: 4px;
  margin-right: 0.2rem;
  cursor: pointer;
}
.controls button:hover {
  background: #444;
}
.volume input {
  width: 150px;
}
.actions {
  margin-top: 2rem;
  text-align: right;
}
.export-btn {
  background-color: #647eff;
  color: white;
  border: none;
  padding: 0.8rem 1.5rem;
  border-radius: 6px;
  font-weight: bold;
  cursor: pointer;
  transition: all 0.2s;
}
.export-btn:hover {
  background-color: #42d392;
}
</style>
