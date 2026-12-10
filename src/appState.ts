import { ref } from 'vue';

/** Template ref bound to the currently rendered route component. */
export const routeComponent = ref();

/** Chart configuration / parameters / rendering (0–2); hidden while choosing. */
export const renderStepIndex = ref<number | null>(null);

/** True only while the wheel-based rendering workbench is visible. */
export const renderWorkbenchActive = ref(false);
