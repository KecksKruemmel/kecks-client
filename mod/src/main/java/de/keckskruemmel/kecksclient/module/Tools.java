package de.keckskruemmel.kecksclient.module;

import de.keckskruemmel.kecksclient.KecksClient;
import de.keckskruemmel.kecksclient.gui.Lang;
import net.minecraft.ChatFormatting;
import net.minecraft.client.CameraType;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.components.debug.DebugScreenEntries;
import net.minecraft.client.gui.components.debug.DebugScreenEntryStatus;
import net.minecraft.network.chat.Component;
import net.minecraft.world.item.ItemStack;

import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.util.List;

public final class Tools {
	private Tools() {
	}

	public static final class Hitboxes extends Module {
		public Hitboxes() {
			super("hitboxes", "Hitboxen", "Zeigt die Hitboxen aller Wesen, wie F3 + B", Category.PVP, false);
		}

		public void tick(Minecraft mc) {
			if (!mc.debugEntries.isCurrentlyEnabled(DebugScreenEntries.ENTITY_HITBOXES)) {
				mc.debugEntries.setStatus(DebugScreenEntries.ENTITY_HITBOXES, DebugScreenEntryStatus.ALWAYS_ON);
			}
		}

		protected void onToggle() {
			if (!enabled) Minecraft.getInstance().debugEntries.setStatus(DebugScreenEntries.ENTITY_HITBOXES, DebugScreenEntryStatus.NEVER);
		}
	}

	public static final class ChatTime extends Module {
		private static final DateTimeFormatter FORMAT = DateTimeFormatter.ofPattern("HH:mm");
		public final Setting.Bool seconds = add(new Setting.Bool("seconds", "Mit Sekunden", false));

		public ChatTime() {
			super("chat_time", "Chat-Uhrzeit", "Setzt vor jede Chatnachricht die Uhrzeit", Category.GAME, false);
		}

		public Component stamp(Component message) {
			if (!enabled) return message;
			String time = seconds.value ? LocalTime.now().format(DateTimeFormatter.ofPattern("HH:mm:ss")) : LocalTime.now().format(FORMAT);
			return Component.literal("[" + time + "] ").withStyle(ChatFormatting.GRAY).append(message);
		}
	}

	public static final class NoToasts extends Module {
		public NoToasts() {
			super("no_toasts", "Keine Hinweisfenster", "Blendet Erfolge, Rezepte und Tipps oben rechts aus", Category.GAME, false);
		}
	}

	public static final class NoPumpkin extends Module {
		public NoPumpkin() {
			super("no_pumpkin", "Kein Kürbisblick", "Entfernt das Kürbis-Bild vor deinem Gesicht", Category.VISUAL, false);
		}
	}

	public static final class NoWater extends Module {
		public NoWater() {
			super("no_water", "Klares Unterwasser", "Entfernt den blauen Wasserfilm auf dem Bildschirm", Category.VISUAL, false);
		}
	}

	public static final class FixedFov extends Module {
		public final Setting.Bool bow = add(new Setting.Bool("bow", "Bogen-Zoom behalten", true));

		public FixedFov() {
			super("fixed_fov", "Fester Blickwinkel", "Sprinten, Tempo und Tränke ändern das Sichtfeld nicht", Category.VISUAL, false);
		}
	}

	public static final class Freelook extends Module {
		public final Setting.Bool third = add(new Setting.Bool("third", "Dritte Person nutzen", true));
		private boolean active;
		private float yaw, pitch;
		private CameraType before;

		public Freelook() {
			super("freelook", "Freelook", "Taste halten und dich umsehen, ohne deine Blickrichtung zu ändern", Category.GAME, false);
		}

		public boolean active() {
			return enabled && active;
		}

		public float yaw() {
			return yaw;
		}

		public float pitch() {
			return pitch;
		}

		public void turn(double dx, double dy) {
			yaw += (float) dx * 0.15f;
			pitch = Math.max(-90f, Math.min(90f, pitch + (float) dy * 0.15f));
		}

		public void tick(Minecraft mc) {
			boolean now = KecksClient.FREELOOK.isDown() && mc.screen == null && mc.player != null;
			if (now && !active) {
				yaw = mc.player.getYRot();
				pitch = mc.player.getXRot();
				before = mc.options.getCameraType();
				if (third.value && before.isFirstPerson()) mc.options.setCameraType(CameraType.THIRD_PERSON_BACK);
			} else if (!now && active) {
				if (before != null && mc.options.getCameraType() != before) mc.options.setCameraType(before);
			}
			active = now;
		}

		protected void onToggle() {
			active = false;
		}
	}

	public static final class DurabilityTip extends Module {
		public DurabilityTip() {
			super("durability_tip", "Haltbarkeit im Tooltip", "Zeigt im Tooltip, wie viel Haltbarkeit übrig ist", Category.GAME, false);
		}

		public void tooltip(ItemStack stack, List<Component> lines) {
			if (!enabled || !stack.isDamageableItem()) return;
			int left = stack.getMaxDamage() - stack.getDamageValue();
			ChatFormatting color = left * 5 < stack.getMaxDamage() ? ChatFormatting.RED : ChatFormatting.GREEN;
			lines.add(Component.literal(Lang.tr("Haltbarkeit: ") + left + " / " + stack.getMaxDamage()).withStyle(color));
		}
	}
}
