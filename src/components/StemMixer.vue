<script setup lang="ts">
import { ref, onMounted, onUnmounted, nextTick } from 'vue';
import WaveSurfer from 'wavesurfer.js';
import { convertFileSrc } from '@tauri-apps/api/core';
import type { StemTrack } from '../types/models';

const props = defineProps<{
  stems: StemTrack[];
}>();

const emit = defineEmits<{
  (e: 'export'): void
}>();

const waveformContainers = ref<HTMLElement[]>([]);
const wavesurfers = ref<WaveSurfer[]>([]);
const isPlaying = ref(false);
const allReady = ref(false);
let readyCount = 0;

// State per track
const trackVolumes = ref<number[]>([]);
const trackMutes = ref<boolean[]>([]);
const trackSolos = ref<boolean[]>([]);

onMounted(async () => {
  await nextTick();
  
  // Initialize state arrays
  trackVolumes.value = props.stems.map(() => 75);
  trackMutes.value = props.stems.map(() => false);
  trackSolos.value = props.stems.map(() => false);

  // Initialize all instances first
  for (let index = 0; index < props.stems.length; index++) {
    const container = waveformContainers.value[index];
    if (!container) continue;

    const ws = WaveSurfer.create({
      container,
      waveColor: '#42d392',
      progressColor: '#647eff',
      cursorColor: '#ffffff',
      height: 60,
      barWidth: 2,
      barGap: 1,
      barRadius: 2,
    });

    ws.on('ready', () => {
      readyCount++;
      if (readyCount === props.stems.length) {
        allReady.value = true;
      }
      ws.setVolume(trackVolumes.value[index] / 100);
    });

    // Keep all tracks in sync if the user seeks on one of them
    ws.on('interaction', () => {
      const currentTime = ws.getCurrentTime();
      wavesurfers.value.forEach((otherWs, i) => {
        if (i !== index) {
          otherWs.setTime(currentTime);
        }
      });
    });

    ws.on('finish', () => {
      if (index === 0) {
        isPlaying.value = false;
        wavesurfers.value.forEach(w => w.stop());
      }
    });

    wavesurfers.value.push(ws);
  }

  // Load them sequentially to prevent freezing the UI
  for (let index = 0; index < props.stems.length; index++) {
    const ws = wavesurfers.value[index];
    const stem = props.stems[index];
    if (ws && stem) {
      const assetUrl = convertFileSrc(stem.file_path);
      try {
        await ws.load(assetUrl);
      } catch (err) {
        console.error('Error loading stem:', stem.name, err);
      }
    }
  }
});

onUnmounted(() => {
  wavesurfers.value.forEach(ws => ws.destroy());
});

const togglePlayPause = () => {
  if (!allReady.value) return;
  
  isPlaying.value = !isPlaying.value;
  wavesurfers.value.forEach(ws => {
    if (isPlaying.value) {
      ws.play();
    } else {
      ws.pause();
    }
  });
};

const updateVolume = (index: number) => {
  const ws = wavesurfers.value[index];
  if (ws && !trackMutes.value[index]) {
    // If there is any solo active, and this track is not soloed, keep it 0
    const anySolo = trackSolos.value.some(s => s);
    if (anySolo && !trackSolos.value[index]) {
      ws.setVolume(0);
    } else {
      ws.setVolume(trackVolumes.value[index] / 100);
    }
  }
};

const toggleMute = (index: number) => {
  trackMutes.value[index] = !trackMutes.value[index];
  applyVolumes();
};

const toggleSolo = (index: number) => {
  trackSolos.value[index] = !trackSolos.value[index];
  applyVolumes();
};

const applyVolumes = () => {
  const anySolo = trackSolos.value.some(s => s);
  
  wavesurfers.value.forEach((ws, i) => {
    if (trackMutes.value[i] || (anySolo && !trackSolos.value[i])) {
      ws.setVolume(0);
    } else {
      ws.setVolume(trackVolumes.value[i] / 100);
    }
  });
};
</script>

<template>
  <div class="mixer">
    <div class="mixer-header">
      <h2>{{ stems.length }}-Stem Mixer</h2>
      <button 
        class="play-btn" 
        :disabled="!allReady"
        @click="togglePlayPause"
      >
        {{ !allReady ? 'Loading...' : (isPlaying ? 'Pause' : 'Play') }}
      </button>
    </div>
    
    <div class="tracks">
      <div v-for="(stem, index) in stems" :key="stem.name" class="track">
        <div class="track-controls">
          <span class="name">{{ stem.name.toUpperCase() }}</span>
          <div class="buttons">
            <button 
              :class="['ctrl-btn', { active: trackMutes[index] }]" 
              @click="toggleMute(index)"
            >M</button>
            <button 
              :class="['ctrl-btn', 'solo', { active: trackSolos[index] }]" 
              @click="toggleSolo(index)"
            >S</button>
          </div>
          <input 
            type="range" 
            min="0" max="100" 
            v-model="trackVolumes[index]" 
            @input="updateVolume(index)" 
            class="vol-slider"
          />
        </div>
        <div class="waveform-container" ref="waveformContainers"></div>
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
.mixer-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 1rem;
}
.play-btn {
  background-color: #42d392;
  color: #121212;
  border: none;
  padding: 0.8rem 2rem;
  border-radius: 20px;
  font-weight: bold;
  font-size: 1.1rem;
  cursor: pointer;
  transition: transform 0.2s;
}
.play-btn:disabled {
  background-color: #555;
  cursor: not-allowed;
  transform: none;
}
.play-btn:not(:disabled):hover {
  transform: scale(1.05);
}
.tracks {
  display: flex;
  flex-direction: column;
  gap: 1.5rem;
  margin-top: 1.5rem;
}
.track {
  display: flex;
  align-items: center;
  background-color: #242424;
  padding: 1rem;
  border-radius: 8px;
  gap: 1rem;
}
.track-controls {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  width: 150px;
  flex-shrink: 0;
}
.name {
  font-weight: bold;
  color: #e0e0e0;
  font-size: 0.9rem;
  letter-spacing: 1px;
}
.buttons {
  display: flex;
  gap: 0.5rem;
}
.ctrl-btn {
  background: #333;
  color: #ccc;
  border: none;
  padding: 0.3rem 0.6rem;
  border-radius: 4px;
  font-weight: bold;
  cursor: pointer;
  transition: all 0.2s;
}
.ctrl-btn.active {
  background: #ff4757;
  color: white;
}
.ctrl-btn.solo.active {
  background: #ffa502;
  color: white;
}
.vol-slider {
  width: 100%;
}
.waveform-container {
  flex-grow: 1;
  background-color: #1a1a1a;
  border-radius: 4px;
  overflow: hidden;
  height: 60px;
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
  color: #121212;
}
</style>
