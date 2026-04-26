export type ProviderReadiness = 'Ready' | 'Planned' | 'Stub';

export interface ProviderDescriptor {
  id: string;
  display_name: string;
  description: string;
  readiness: ProviderReadiness;
  can_run: boolean;
  unavailable_reason: string | null;
}

export type JobState = 'Queued' | 'Running' | 'Completed' | 'Failed';

export interface StemTrack {
  name: string;
  file_path: string;
}

export interface Job {
  id: string;
  file_path: string;
  state: JobState;
  progress_percent: number | null;
  progress_message: string | null;
  stems: StemTrack[] | null;
  error: string | null;
}
