<script setup lang="ts">
defineProps<{ left?: boolean }>();
</script>

<template>
  <v-icon
    icon="mdi-chevron-right"
    size="20"
    class="render-action-chevron"
    :class="{ 'points-left': left }"
    aria-hidden="true" />
</template>

<style scoped>
.render-action-chevron {
  flex-shrink: 0;
  transition: transform 0.5s ease-in-out;
}
.render-action-chevron.points-left { transform: scaleX(-1); }
@media (prefers-reduced-motion: reduce) {
  .render-action-chevron { transition: none; }
}
</style>
