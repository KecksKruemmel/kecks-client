package de.keckskruemmel.kecksclient.hud;

import de.keckskruemmel.kecksclient.gui.Draw;
import de.keckskruemmel.kecksclient.gui.Lang;
import de.keckskruemmel.kecksclient.module.Extras;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.gui.GuiGraphics;
import de.keckskruemmel.kecksclient.module.Setting;
import net.minecraft.client.Minecraft;
import net.minecraft.client.resources.language.I18n;
import net.minecraft.world.effect.MobEffectInstance;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.ai.attributes.Attributes;
import net.minecraft.world.entity.animal.equine.AbstractHorse;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.item.BowItem;
import net.minecraft.world.item.Item;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.phys.BlockHitResult;
import net.minecraft.world.phys.HitResult;

import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Locale;

public final class MoreHud {
	private MoreHud() {
	}

	private static String one(double v) {
		return String.format(Locale.GERMANY, "%.1f", v);
	}

	public static final class Effects extends HudModule {
		public Effects() {
			super("effects", "Effekte", "Aktive Tränke mit Restzeit", false, 0.8, 0.3);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null) return List.of();
			List<String> out = new ArrayList<>();
			for (MobEffectInstance e : mc.player.getActiveEffects()) {
				String name = I18n.get(e.getDescriptionId()) + (e.getAmplifier() > 0 ? " " + (e.getAmplifier() + 1) : "");
				String time;
				if (e.isInfiniteDuration()) time = "∞";
				else {
					int s = e.getDuration() / 20;
					time = s / 60 + ":" + String.format(Locale.ROOT, "%02d", s % 60);
				}
				out.add(name + "  " + time);
			}
			return out;
		}
	}

	public static final class LookInfo extends HudModule {
		private final Setting.Bool blocks = add(new Setting.Bool("blocks", "Blöcke zeigen", true));

		public LookInfo() {
			super("look_info", "Blick-Info", "Zeigt, worauf du schaust, bei Mobs mit Leben", false, 0.44, 0.01);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.level == null) return List.of();
			Entity target = mc.crosshairPickEntity;
			if (target != null) {
				String name = target.getDisplayName().getString();
				if (target instanceof LivingEntity l) return List.of(name, one(l.getHealth()) + " / " + one(l.getMaxHealth()) + Lang.tr(" Leben"));
				return List.of(name);
			}
			if (blocks.value && mc.hitResult instanceof BlockHitResult hit && hit.getType() == HitResult.Type.BLOCK) {
				return List.of(mc.level.getBlockState(hit.getBlockPos()).getBlock().getName().getString());
			}
			return List.of();
		}
	}

	public static final class Totems extends HudModule {
		public Totems() {
			super("totems", "Totems", "Totems im Inventar und eigene Pops", false, 0.005, 0.5);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null) return List.of();
			int have = 0;
			for (int i = 0; i < mc.player.getInventory().getContainerSize(); i++) {
				ItemStack s = mc.player.getInventory().getItem(i);
				if (s.is(net.minecraft.world.item.Items.TOTEM_OF_UNDYING)) have += s.getCount();
			}
			int pops = Extras.TotemPops.POPS.getOrDefault(mc.player.getGameProfile().name(), 0);
			return List.of(have + Lang.tr(" Totems") + (pops > 0 ? ", " + pops + Lang.tr(" verbraucht") : ""));
		}
	}

	public static final class Combo extends HudModule {
		public Combo() {
			super("combo", "Combo", "Treffer in Folge, ohne selbst getroffen zu werden", false, 0.005, 0.55);
		}

		protected List<String> lines(Minecraft mc) {
			return Extras.Combat.combo > 1 ? List.of(Extras.Combat.combo + Lang.tr(" Combo")) : List.of(Lang.tr("0 Combo"));
		}
	}

	public static final class Reach extends HudModule {
		public Reach() {
			super("reach", "Reichweite", "Abstand deines letzten Treffers", false, 0.005, 0.6);
		}

		protected List<String> lines(Minecraft mc) {
			return List.of(Extras.Combat.reach > 0 ? String.format(Locale.GERMANY, "%.2f m", Extras.Combat.reach) : "– m");
		}
	}

	public static final class Saturation extends HudModule {
		public Saturation() {
			super("saturation", "Sättigung", "Hunger und versteckte Sättigung als Zahl", false, 0.005, 0.65);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null) return List.of();
			var food = mc.player.getFoodData();
			return List.of(food.getFoodLevel() + Lang.tr(" Hunger, ") + one(food.getSaturationLevel()) + Lang.tr(" Sättigung"));
		}
	}

	public static final class Durability extends HudModule {
		public Durability() {
			super("durability", "Haltbarkeit", "Haltbarkeit des Gegenstands in der Hand", false, 0.005, 0.7);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null) return List.of();
			ItemStack s = mc.player.getMainHandItem();
			if (!s.isDamageableItem()) return List.of();
			int left = s.getMaxDamage() - s.getDamageValue();
			String warn = left * 10 < s.getMaxDamage() ? Lang.tr("  Fast kaputt!") : "";
			return List.of(left + " / " + s.getMaxDamage() + warn);
		}
	}

	public static final class Mount extends HudModule {
		public Mount() {
			super("mount", "Reittier", "Leben, Tempo und Sprungkraft deines Reittiers", true, 0.005, 0.75);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null || !(mc.player.getVehicle() instanceof LivingEntity ride)) return List.of();
			List<String> out = new ArrayList<>();
			out.add(one(ride.getHealth()) + " / " + one(ride.getMaxHealth()) + Lang.tr(" Leben"));
			out.add(one(ride.getAttributeValue(Attributes.MOVEMENT_SPEED) * 42.16) + " m/s");
			if (ride instanceof AbstractHorse) out.add(Lang.tr("Sprung ") + one(ride.getAttributeValue(Attributes.JUMP_STRENGTH)));
			return out;
		}
	}

	public static final class BowCharge extends HudModule {
		public BowCharge() {
			super("bow_charge", "Bogen-Spannung", "Wie weit dein Bogen gespannt ist", false, 0.52, 0.55);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null || !mc.player.isUsingItem() || !(mc.player.getUseItem().getItem() instanceof BowItem)) return List.of();
			float power = BowItem.getPowerForTime(mc.player.getTicksUsingItem());
			return List.of(power >= 1 ? Lang.tr("Bogen voll") : Lang.tr("Bogen ") + Math.round(power * 100) + " %");
		}
	}

	public static final class Cooldowns extends HudModule {
		public Cooldowns() {
			super("cooldowns", "Abklingzeiten", "Perlen, Windkugeln, Schild und mehr mit Restzeit", false, 0.52, 0.6);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null) return List.of();
			var inv = mc.player.getInventory();
			LinkedHashSet<Item> seen = new LinkedHashSet<>();
			List<String> out = new ArrayList<>();
			for (int i = 0; i <= 9; i++) {
				ItemStack s = i == 9 ? mc.player.getOffhandItem() : inv.getItem(i);
				if (s.isEmpty() || !seen.add(s.getItem())) continue;
				float left = mc.player.getCooldowns().getCooldownPercent(s, 0);
				if (left > 0) out.add(s.getHoverName().getString() + " " + Math.round(left * 100) + " %");
			}
			return out;
		}
	}

	public static final class Supplies extends HudModule {
		public Supplies() {
			super("supplies", "Vorräte", "Pfeile, Wurftränke, Goldäpfel und Perlen im Inventar", false, 1, 0.4);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null) return List.of();
			int arrows = 0, potions = 0, apples = 0, pearls = 0;
			var inv = mc.player.getInventory();
			for (int i = 0; i < inv.getContainerSize(); i++) {
				ItemStack s = inv.getItem(i);
				if (s.is(Items.ARROW) || s.is(Items.SPECTRAL_ARROW) || s.is(Items.TIPPED_ARROW)) arrows += s.getCount();
				else if (s.is(Items.SPLASH_POTION) || s.is(Items.LINGERING_POTION)) potions += s.getCount();
				else if (s.is(Items.GOLDEN_APPLE) || s.is(Items.ENCHANTED_GOLDEN_APPLE)) apples += s.getCount();
				else if (s.is(Items.ENDER_PEARL)) pearls += s.getCount();
			}
			List<String> out = new ArrayList<>();
			if (arrows > 0) out.add(arrows + Lang.tr(" Pfeile"));
			if (potions > 0) out.add(potions + Lang.tr(" Wurftränke"));
			if (apples > 0) out.add(apples + Lang.tr(" Goldäpfel"));
			if (pearls > 0) out.add(pearls + Lang.tr(" Perlen"));
			return out;
		}
	}

	public static final class Opponent extends HudModule {
		public Opponent() {
			super("opponent", "Nächster Gegner", "Name, Abstand und Leben des nächsten Spielers", false, 0.52, 0.65);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null || mc.level == null) return List.of();
			Player best = null;
			double bestDist = 64 * 64;
			for (Player p : mc.level.players()) {
				if (p == mc.player || p.isSpectator() || p.isInvisible()) continue;
				double d = p.distanceToSqr(mc.player);
				if (d < bestDist) {
					bestDist = d;
					best = p;
				}
			}
			if (best == null) return List.of();
			return List.of(best.getGameProfile().name() + "  " + one(Math.sqrt(bestDist)) + " m, " + one(best.getHealth()) + Lang.tr(" Leben"));
		}
	}

	public static final class TargetHud extends HudModule {
		public TargetHud() {
			super("target_hud", "Ziel-HUD", "Name, Leben, Rüstung und Abstand von dem, den du zuletzt getroffen hast", false, 0.52, 0.72);
		}

		private LivingEntity target(Minecraft mc) {
			LivingEntity t = Extras.Combat.target;
			if (t == null || mc.player == null || t.isRemoved() || System.currentTimeMillis() - Extras.Combat.targetAt > 6000) return null;
			return t;
		}

		private String info(Minecraft mc, LivingEntity t) {
			return one(t.getHealth()) + " \u2764  " + t.getArmorValue() + Lang.tr(" Rüstung  ") + one(mc.player.distanceTo(t)) + " m";
		}

		protected int contentWidth(Minecraft mc) {
			LivingEntity t = target(mc);
			if (t == null) return 0;
			boolean pixel = Modules.STYLE.pixel.value;
			return Math.max(90, Math.max(Draw.width(t.getDisplayName().getString(), pixel), Draw.width(info(mc, t), pixel)));
		}

		protected int contentHeight(Minecraft mc) {
			return 25;
		}

		protected void drawContent(GuiGraphics g, Minecraft mc, int x, int y) {
			LivingEntity t = target(mc);
			if (t == null) return;
			HudStyle style = Modules.STYLE;
			int w = contentWidth(mc);
			Draw.string(g, t.getDisplayName().getString(), x, y, style.color(), style.pixel.value, style.shadow.value);
			float share = Math.max(0, Math.min(1, t.getHealth() / t.getMaxHealth()));
			int bar = share > 0.5f ? 0xFF7EE07E : share > 0.25f ? 0xFFFFC94A : 0xFFFF5555;
			g.fill(x, y + 11, x + w, y + 14, 0x60000000);
			g.fill(x, y + 11, x + Math.round(w * share), y + 14, bar);
			Draw.string(g, info(mc, t), x, y + 17, style.color(), style.pixel.value, style.shadow.value);
		}
	}

	public static final class Kills extends HudModule {
		public Kills() {
			super("kills", "Kills", "Deine Kills in dieser Welt und die aktuelle Serie", false, 0.005, 0.8);
		}

		protected List<String> lines(Minecraft mc) {
			int k = Extras.Combat.kills, s = Extras.Combat.streak;
			return List.of(k + (k == 1 ? Lang.tr(" Kill") : Lang.tr(" Kills")) + (s > 1 ? Lang.tr(", Serie ") + s : ""));
		}
	}

	public static final class SprintStatus extends HudModule {
		public SprintStatus() {
			super("sprint_status", "Sprint-Status", "Zeigt, ob du sprintest oder schleichst", false, 0.005, 0.85);
		}

		protected List<String> lines(Minecraft mc) {
			if (mc.player == null) return List.of();
			if (mc.player.isShiftKeyDown()) return List.of("Schleichen");
			if (mc.player.isSprinting()) return List.of("Sprinten");
			return List.of();
		}
	}
}
