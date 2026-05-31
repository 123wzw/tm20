import type { AlarmThreshold } from '../types'

const API_BASE = '/api'

export async function getThresholds(): Promise<AlarmThreshold[]> {
  const response = await fetch(`${API_BASE}/thresholds`)
  if (!response.ok) {
    throw new Error('Failed to fetch thresholds')
  }
  return response.json()
}

export async function updateThreshold(threshold: Partial<AlarmThreshold>): Promise<AlarmThreshold> {
  const response = await fetch(`${API_BASE}/thresholds`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify(threshold),
  })
  if (!response.ok) {
    throw new Error('Failed to update threshold')
  }
  return response.json()
}

export async function deleteThreshold(id: string): Promise<void> {
  const response = await fetch(`${API_BASE}/thresholds/${id}`, {
    method: 'DELETE',
  })
  if (!response.ok) {
    throw new Error('Failed to delete threshold')
  }
}
