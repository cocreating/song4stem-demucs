<script setup lang="ts">
import { open } from '@tauri-apps/plugin-dialog';

const emit = defineEmits<{
  (e: 'file-selected', path: string): void
}>();

const selectFile = async () => {
  const selected = await open({
    multiple: false,
    filters: [{
      name: 'Audio',
      extensions: ['wav', 'mp3', 'flac', 'aiff', 'aif', 'm4a']
    }]
  });
  
  if (selected && typeof selected === 'string') {
    emit('file-selected', selected);
  }
};
</script>

<template>
  <div class="uploader" @click="selectFile">
    <div class="drop-zone">
      <p>Click to select an audio file to separate</p>
      <span>Supports WAV, MP3, FLAC, AIFF, M4A</span>
    </div>
  </div>
</template>

<style scoped>
.uploader {
  margin: 2rem 0;
  cursor: pointer;
}
.drop-zone {
  border: 2px dashed #42d392;
  border-radius: 12px;
  padding: 4rem 2rem;
  text-align: center;
  background-color: rgba(66, 211, 146, 0.05);
  transition: all 0.2s ease;
}
.drop-zone:hover {
  background-color: rgba(66, 211, 146, 0.1);
  border-color: #647eff;
}
.drop-zone p {
  font-size: 1.2rem;
  margin-bottom: 0.5rem;
  color: #fff;
}
.drop-zone span {
  font-size: 0.9rem;
  color: #aaa;
}
</style>
