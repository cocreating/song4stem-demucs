import { invoke } from '@tauri-apps/api/core';
import type { ProviderDescriptor, Job } from '../types/models';

export async function listProviderState(): Promise<ProviderDescriptor[]> {
  return await invoke('list_provider_state');
}

export async function getActiveProvider(): Promise<string | null> {
  return await invoke('get_active_provider');
}

export async function setActiveProvider(id: string): Promise<void> {
  return await invoke('set_active_provider', { id });
}

export async function getJob(): Promise<Job | null> {
  return await invoke('get_job');
}

export async function startSeparation(filePath: string): Promise<Job> {
  return await invoke('start_separation', { filePath });
}

export async function cancelSeparation(): Promise<void> {
  return await invoke('cancel_separation');
}

export async function exportStems(targetDir: string): Promise<void> {
  return await invoke('export_stems', { targetDir });
}
