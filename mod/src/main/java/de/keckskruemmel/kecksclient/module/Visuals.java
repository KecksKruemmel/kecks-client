package de.keckskruemmel.kecksclient.module;

import de.keckskruemmel.kecksclient.gui.Draw;
import net.minecraft.client.Camera;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.debug.DebugScreenEntries;
import net.minecraft.client.gui.components.debug.DebugScreenEntryStatus;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.MutableComponent;
import net.minecraft.network.chat.Style;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.phys.Vec3;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.concurrent.ThreadLocalRandom;

public final class Visuals {
	private static final String[] COLOR_NAMES = {"Weiß", "Akzent", "Rot", "Grün", "Aqua", "Gelb", "Pink"};

	private Visuals() {
	}

	public static final class ChunkBorders extends Module {
		public ChunkBorders() {
			super("chunk_borders", "Chunk-Grenzen", "Zeigt die Chunk-Grenzen, wie F3 + G", Category.GAME, false);
		}

		public void tick(Minecraft mc) {
			if (!mc.debugEntries.isCurrentlyEnabled(DebugScreenEntries.CHUNK_BORDERS)) {
				mc.debugEntries.setStatus(DebugScreenEntries.CHUNK_BORDERS, DebugScreenEntryStatus.ALWAYS_ON);
			}
		}

		protected void onToggle() {
			if (!enabled) Minecraft.getInstance().debugEntries.setStatus(DebugScreenEntries.CHUNK_BORDERS, DebugScreenEntryStatus.NEVER);
		}
	}

	public static final class NickHider extends Module {
		public final Setting.Choice alias = add(new Setting.Choice("alias", "Angezeigter Name", 0, "Spieler", "Du", "Kecks"));

		public NickHider() {
			super("nick_hider", "Nick-Versteck", "Ersetzt deinen Namen in Chat, Tabliste und über dem Kopf, praktisch für Videos", Category.GAME, false);
		}

		private static final String[] NAMES = {"Spieler", "Du", "Kecks"};

		private String real() {
			Minecraft mc = Minecraft.getInstance();
			return mc.player == null ? null : mc.player.getGameProfile().name();
		}

		public Component hide(Component message) {
			String real = real();
			if (!enabled || real == null || real.isEmpty()) return message;
			String shown = NAMES[alias.index];
			boolean[] changed = {false};
			MutableComponent out = Component.empty();
			message.visit((style, text) -> {
				if (text.contains(real)) changed[0] = true;
				out.append(Component.literal(text.replace(real, shown)).withStyle(style));
				return Optional.empty();
			}, Style.EMPTY);
			return changed[0] ? out : message;
		}
	}

	public static final class OutlineColor extends Module {
		public final Setting.Choice color = add(new Setting.Choice("color", "Farbe", 4, COLOR_NAMES));

		public OutlineColor() {
			super("block_outline", "Block-Umriss", "Färbt den Rahmen um den anvisierten Block", Category.VISUAL, false);
		}

		public int rgb() {
			return Extras.color(color);
		}
	}

	public static final class ItemPhysics extends Module {
		public ItemPhysics() {
			super("item_physics", "Item-Physik", "Fallengelassene Items liegen flach am Boden, ohne Drehen und Schweben", Category.VISUAL, false);
		}
	}

	public static final class DamageNumbers extends Module {
		public final Setting.Number scale = add(new Setting.Number("scale", "Größe", 1, 0.6, 2, 0.1, "x"));
		public final Setting.Number range = add(new Setting.Number("range", "Reichweite", 24, 8, 64, 4, " Blöcke"));

		private record Pop(Vec3 pos, String text, long born, double drift) {
		}

		private final Map<Integer, Float> last = new HashMap<>();
		private final List<Pop> pops = new ArrayList<>();
		private long tick;

		public DamageNumbers() {
			super("damage_numbers", "Schadenszahlen", "Zeigt über getroffenen Wesen, wie viel Schaden sie nehmen", Category.PVP, false);
		}

		protected void onToggle() {
			last.clear();
			pops.clear();
		}

		public void tick(Minecraft mc) {
			tick++;
			if (mc.level == null || mc.player == null) return;
			double r = range.value * range.value;
			Map<Integer, Float> now = new HashMap<>();
			for (Entity e : mc.level.entitiesForRendering()) {
				if (!(e instanceof LivingEntity le) || e == mc.player || e.distanceToSqr(mc.player) > r) continue;
				float hp = le.getHealth() + le.getAbsorptionAmount();
				now.put(e.getId(), hp);
				Float before = last.get(e.getId());
				if (before != null && before - hp >= 0.5f) {
					double drift = (ThreadLocalRandom.current().nextDouble() - 0.5) * 0.6;
					pops.add(new Pop(e.position().add(drift, e.getBbHeight() + 0.2, 0), "-" + String.format(java.util.Locale.ROOT, "%.1f", before - hp).replace(".0", ""), tick, drift));
				}
			}
			last.clear();
			last.putAll(now);
			pops.removeIf(p -> tick - p.born > 24);
		}

		public void draw(GuiGraphics g, Minecraft mc, float partial) {
			if (!enabled || pops.isEmpty()) return;
			Camera cam = mc.gameRenderer.getMainCamera();
			var fwd = cam.forwardVector();
			var up = cam.upVector();
			var left = cam.leftVector();
			Vec3 cp = cam.position();
			int w = g.guiWidth(), h = g.guiHeight();
			double f = (h / 2.0) / Math.tan(Math.toRadians(mc.options.fov().get()) / 2);
			Iterator<Pop> it = pops.iterator();
			while (it.hasNext()) {
				Pop p = it.next();
				float age = (tick - p.born) + partial;
				double rise = age * 0.035;
				double dx = p.pos.x - cp.x, dy = p.pos.y + rise - cp.y, dz = p.pos.z - cp.z;
				double z = dx * fwd.x() + dy * fwd.y() + dz * fwd.z();
				if (z < 0.3) continue;
				double x = -(dx * left.x() + dy * left.y() + dz * left.z());
				double y = dx * up.x() + dy * up.y() + dz * up.z();
				float sx = (float) (w / 2.0 + x / z * f), sy = (float) (h / 2.0 - y / z * f);
				float s = (float) (scale.value * Math.max(0.7, Math.min(2.2, 5 / z)));
				int alpha = (int) (255 * Math.min(1f, (24 - age) / 8f));
				if (alpha < 8) continue;
				int color = (alpha << 24) | 0xFF5555;
				g.pose().pushMatrix();
				g.pose().translate(sx, sy);
				g.pose().scale(s, s);
				Draw.string(g, p.text, -Draw.width(p.text) / 2, -4, color, false, true);
				g.pose().popMatrix();
			}
		}
	}
}
