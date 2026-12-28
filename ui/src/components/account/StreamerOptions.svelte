<script lang="ts">
  import { StreamerOption } from "../../lib/accounts/accounts.constants";
  import type { BettingStopType } from "../../lib/accounts/predictions.utils";
  import { ChatPresence } from "../../lib/bindings/ChatPresence";
  import type { StreamerSettingsType } from "../../lib/bindings/StreamerSettingsType";
  import { t } from "../../lib/i18n/i18n.svelte";
  import { TWITCH_BONUS_CHEST_MINUTES } from "../../lib/points/points.constants";
  import { strong } from "../../lib/text.utils";
  import FormField from "../ui/FormField.svelte";
  import Select from "../ui/Select.svelte";
  import Setting from "../ui/Setting.svelte";
  import SwitchedPart from "../ui/SwitchedPart.svelte";
  import { MenuAlign } from "../ui/menu.constants";
  import PredictionOptions from "./points/PredictionOptions.svelte";

  type StreamerOptionsPropsType = {
    options: StreamerSettingsType;
    mixed?: StreamerOption[];
    onchange?: (option: StreamerOption) => void;
    lost?: number;
    stopped?: BettingStopType;
  };

  let {
    options = $bindable(),
    mixed = [],
    onchange,
    lost,
    stopped,
  }: StreamerOptionsPropsType = $props();

  const chatOptions = $derived([
    { value: ChatPresence.ONLINE, label: t.chat_online(), description: t.chat_online_hint() },
    { value: ChatPresence.ALWAYS, label: t.chat_always(), description: t.chat_always_hint() },
    { value: ChatPresence.OFFLINE, label: t.chat_offline(), description: t.chat_offline_hint() },
    { value: ChatPresence.NEVER, label: t.chat_never(), description: t.chat_never_hint() },
  ]);

  const isMixed = (option: StreamerOption): boolean => mixed.includes(option);

  const protects = $derived(isMixed(StreamerOption.WATCH_STREAK) || options.watch_streak);

  const markOf = (option: StreamerOption): string | undefined =>
    isMixed(option) ? t.streamer_option_mixed() : undefined;

  const shown = <T,>(option: StreamerOption, value: T): T | null =>
    isMixed(option) ? null : value;

  const change = (option: StreamerOption, apply: () => void): void => {
    apply();
    onchange?.(option);
  };
</script>

<!-- ! Two columns only where its own box has room: a grid card or a dialog narrower keeps one. -->
<div class="@container">
  <div class="grid gap-x-8 gap-y-4 @xl:grid-cols-2">
    <div class="flex flex-col">
      <Setting
        title={t.streamer_claim_bonus()}
        description={t.streamer_claim_bonus_hint({ minutes: strong(TWITCH_BONUS_CHEST_MINUTES) })}
        checked={shown(StreamerOption.CLAIM_BONUS, options.claim_bonus) ?? false}
        disabled={false}
        mark={markOf(StreamerOption.CLAIM_BONUS)}
        onchange={(value) =>
          change(StreamerOption.CLAIM_BONUS, () => (options.claim_bonus = value))}
      />
      <Setting
        title={t.streamer_watch_streak()}
        description={t.streamer_watch_streak_hint()}
        checked={shown(StreamerOption.WATCH_STREAK, options.watch_streak) ?? false}
        disabled={false}
        mark={markOf(StreamerOption.WATCH_STREAK)}
        onchange={(value) =>
          change(StreamerOption.WATCH_STREAK, () => (options.watch_streak = value))}
      />
      <Setting
        title={t.streamer_save_streak()}
        description={protects
          ? t.streamer_save_streak_hint()
          : t.streamer_save_streak_off({ option: strong(t.streamer_watch_streak()) })}
        checked={protects && (shown(StreamerOption.SAVE_STREAK, options.save_streak) ?? false)}
        disabled={!protects}
        mark={protects ? markOf(StreamerOption.SAVE_STREAK) : undefined}
        onchange={(value) =>
          change(StreamerOption.SAVE_STREAK, () => (options.save_streak = value))}
      />
      <SwitchedPart on={protects} class="border-y">
        <Setting
          title={t.streamer_streak_only()}
          description={t.streamer_streak_only_hint()}
          checked={shown(StreamerOption.STREAK_ONLY, options.streak_only) ?? false}
          disabled={false}
          mark={markOf(StreamerOption.STREAK_ONLY)}
          onchange={(value) =>
            change(StreamerOption.STREAK_ONLY, () => (options.streak_only = value))}
        />
      </SwitchedPart>
      <Setting
        title={t.streamer_follow_raids()}
        description={t.streamer_follow_raids_hint()}
        checked={shown(StreamerOption.FOLLOW_RAIDS, options.follow_raids) ?? false}
        disabled={false}
        mark={markOf(StreamerOption.FOLLOW_RAIDS)}
        onchange={(value) =>
          change(StreamerOption.FOLLOW_RAIDS, () => (options.follow_raids = value))}
      />
      <Setting
        title={t.streamer_claim_moments()}
        description={t.streamer_claim_moments_hint()}
        checked={shown(StreamerOption.CLAIM_MOMENTS, options.claim_moments) ?? false}
        disabled={false}
        mark={markOf(StreamerOption.CLAIM_MOMENTS)}
        onchange={(value) =>
          change(StreamerOption.CLAIM_MOMENTS, () => (options.claim_moments = value))}
      />
      <Setting
        title={t.streamer_community_goals()}
        description={t.streamer_community_goals_hint()}
        checked={shown(StreamerOption.COMMUNITY_GOALS, options.community_goals) ?? false}
        disabled={false}
        mark={markOf(StreamerOption.COMMUNITY_GOALS)}
        onchange={(value) =>
          change(StreamerOption.COMMUNITY_GOALS, () => (options.community_goals = value))}
      />
      <div class="border-t pt-4">
        <FormField id="streamer-chat" label={t.streamer_chat()} hint={t.streamer_chat_hint()}>
          <Select
            id="streamer-chat"
            value={shown(StreamerOption.CHAT, options.chat)}
            options={chatOptions}
            label={t.streamer_chat()}
            placeholder={markOf(StreamerOption.CHAT)}
            align={MenuAlign.LEFT}
            onchange={(chat) => change(StreamerOption.CHAT, () => (options.chat = chat))}
          />
        </FormField>
      </div>
    </div>
    <PredictionOptions
      bind:predictions={options.predictions}
      login={options.login}
      {mixed}
      {onchange}
      {lost}
      {stopped}
    />
  </div>
</div>
