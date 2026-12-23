<script lang="ts">
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import StreamerOptions from "./StreamerOptions.svelte";

  // ! What « Add the channels I follow » gives the channels it adds: a channel's own switch is none
  // of it.
  let { options = $bindable() }: { options: StreamerSettingsType } = $props();
</script>

<StreamerOptions bind:options />
