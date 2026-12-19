import type { RewardKindViewType } from "../lib/accounts/reward-priority.utils";
import { BenefitKind } from "../lib/bindings/BenefitKind";
import { t } from "../lib/i18n/i18n.svelte";
import { IconName } from "../lib/icons.constants";

export const PLATFORM_REWARD_KINDS = {
  [BenefitKind.OTHER]: {
    icon: IconName.GIFT,
    label: () => t.reward_kind_other(),
    hint: () => t.reward_kind_other_hint(),
    named: false,
  },
} satisfies Partial<Record<BenefitKind, RewardKindViewType>>;
