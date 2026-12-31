<script lang="ts">
  import type { Snippet } from "svelte";

  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import StreamerOptions from "./StreamerOptions.svelte";

  // ! What « Add the channels I follow » gives the channels it adds: a channel's own switch is none
  // of it. `beside`: the strategies it gives them.
  let { options = $bindable(), beside }: { options: StreamerSettingsType; beside: Snippet } =
    $props();
</script>

<StreamerOptions bind:options {beside} />
