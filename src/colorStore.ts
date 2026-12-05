import { ref } from 'vue';
import { getSetting, saveSettings } from './settingsStore';

export const mainColor = ref(getSetting('mainColor') || '#82b1ff');
export const bgColor = ref(getSetting('bgColor') || '#1e1e2e');
export const subColor = ref(getSetting('subColor') || '#cba6f7');

export async function setThemeColors(colors: Partial<Record<'mainColor' | 'bgColor' | 'subColor', string>>) {
  await saveSettings(colors);
  if (colors.mainColor !== undefined) mainColor.value = colors.mainColor;
  if (colors.bgColor !== undefined) bgColor.value = colors.bgColor;
  if (colors.subColor !== undefined) subColor.value = colors.subColor;
}
