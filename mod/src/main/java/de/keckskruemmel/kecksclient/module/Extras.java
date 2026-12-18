package de.keckskruemmel.kecksclient.module;

import de.keckskruemmel.kecksclient.gui.Draw;
import de.keckskruemmel.kecksclient.gui.Lang;
import net.minecraft.ChatFormatting;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.ChatScreen;
import net.minecraft.client.resources.sounds.SimpleSoundInstance;
import net.minecraft.core.particles.ParticleTypes;
import net.minecraft.core.particles.SimpleParticleType;
import net.minecraft.sounds.SoundEvent;
import net.minecraft.sounds.SoundEvents;
import com.mojang.blaze3d.vertex.PoseStack;
import net.minecraft.world.effect.MobEffects;
import net.minecraft.world.entity.EntitySpawnReason;
import net.minecraft.world.entity.EntityType;
import net.minecraft.world.entity.EquipmentSlot;
import net.minecraft.world.entity.HumanoidArm;
import net.minecraft.world.entity.LightningBolt;
import net.minecraft.world.item.Items;
import net.minecraft.core.BlockPos;
import net.minecraft.core.component.DataComponents;
import net.minecraft.network.chat.Component;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.entity.LivingEntity;
import net.minecraft.world.entity.player.Player;
import net.minecraft.world.food.FoodProperties;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.level.GameType;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;

import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.concurrent.ThreadLocalRandom;

public final class Extras {
	private static final int[] COLORS = {0xFFFFFFFF, 0, 0xFFFF5555, 0xFF55FF55, 0xFF55FFFF, 0xFFFFFF55, 0xFFFF55FF};
	private static final String[] COLOR_NAMES = {"Weiß", "Akzent", "Rot", "Grün", "Aqua", "Gelb", "Pink"};

	private Extras() {
	}

	static int color(Setting.Choice choice) {
		return choice.index == 1 ? Draw.accent() : COLORS[choice.index];
	}

	public static final class Crosshair extends Module {
		public final Setting.Choice shape = add(new Setting.Choice("shape", "Form", 0, "Kreuz", "Punkt", "Kreuz mit Punkt", "Kreis"));
		public final Setting.Choice color = add(new Setting.Choice("color", "Farbe", 0, COLOR_NAMES));
		public final Setting.Number size = add(new Setting.Number("size", "Größe", 5, 2, 12, 1, " px"));
		public final Setting.Number gap = add(new Setting.Number("gap", "Lücke", 2, 0, 6, 1, " px"));
		public final Setting.Number thickness = add(new Setting.Number("thickness", "Dicke", 1, 1, 3, 1, " px"));
		public final Setting.Bool target = add(new Setting.Bool("target", "Rot auf Gegnern", true));
		public final Setting.Bool outline = add(new Setting.Bool("outline", "Schwarzer Rand", true));
		public final Setting.Bool cooldown = add(new Setting.Bool("cooldown", "Angriffs-Ladebalken", true));

		public Crosshair() {
			super("crosshair", "Fadenkreuz", "Eigenes Fadenkreuz mit Form, Farbe und Größe", Category.PVP, false);
		}

		public void draw(GuiGraphics g, Minecraft mc) {
			if (!mc.options.getCameraType().isFirstPerson() || mc.player == null) return;
			if (mc.gameMode != null && mc.gameMode.getPlayerMode() == GameType.SPECTATOR && mc.crosshairPickEntity == null) return;
			boolean hostile = target.value && mc.crosshairPickEntity instanceof LivingEntity;
			drawAt(g, g.guiWidth() / 2, g.guiHeight() / 2, hostile, cooldown.value ? mc.player.getAttackStrengthScale(0) : 1);
		}

		public int previewSize() {
			return (int) (size.value + gap.value) * 2 + 14 + (cooldown.value ? 8 : 0);
		}

		public void drawAt(GuiGraphics g, int cx, int cy, boolean hostile, float strength) {
			int c = hostile ? 0xFFFF4040 : color(color);
			int s = (int) size.value, gp = (int) gap.value, t = (int) thickness.value;
			int lo = -(t / 2), hi = lo + t;
			if (outline.value) shape(g, cx, cy, s, gp, lo - 1, hi + 1, 0xC0000000, true);
			shape(g, cx, cy, s, gp, lo, hi, c, false);
			if (cooldown.value && strength < 1) {
				int w = 16, x = cx - w / 2, y = cy + s + gp + 4;
				g.fill(x, y, x + w, y + 2, 0x90000000);
				g.fill(x, y, x + Math.round(w * strength), y + 2, c);
			}
		}

		private void shape(GuiGraphics g, int cx, int cy, int s, int gp, int lo, int hi, int c, boolean border) {
			int pad = border ? 1 : 0;
			if (shape.index == 0 || shape.index == 2) {
				g.fill(cx - gp - s - pad, cy + lo, cx - gp + pad, cy + hi, c);
				g.fill(cx + gp + 1 - pad, cy + lo, cx + gp + s + 1 + pad, cy + hi, c);
				g.fill(cx + lo, cy - gp - s - pad, cx + hi, cy - gp + pad, c);
				g.fill(cx + lo, cy + gp + 1 - pad, cx + hi, cy + gp + s + 1 + pad, c);
			}
			if (shape.index == 1 || shape.index == 2) g.fill(cx + lo, cy + lo, cx + hi, cy + hi, c);
			if (shape.index == 3) {
				int r = s + gp;
				for (int a = 0; a < 48; a++) {
					double rad = a * Math.PI * 2 / 48;
					int x = cx + (int) Math.round(Math.cos(rad) * r), y = cy + (int) Math.round(Math.sin(rad) * r);
					g.fill(x + lo - pad, y + lo - pad, x + hi + pad, y + hi + pad, c);
				}
			}
		}
	}

	public static final class TargetOutline extends Module {
		public final Setting.Choice color = add(new Setting.Choice("color", "Farbe", 2, COLOR_NAMES));
		public final Setting.Bool players = add(new Setting.Bool("players", "Nur Spieler", false));

		public TargetOutline() {
			super("target_outline", "Ziel-Umriss", "Umrandet, wen du gerade anvisierst", Category.PVP, false);
		}

		public int rgb() {
			return color(color) & 0xFFFFFF;
		}

		public boolean marks(Entity e) {
			Minecraft mc = Minecraft.getInstance();
			return enabled && e == mc.crosshairPickEntity && e instanceof LivingEntity && (!players.value || e instanceof Player);
		}
	}

	public static final class PingNumbers extends Module {
		public PingNumbers() {
			super("ping_numbers", "Ping als Zahl", "Tabliste zeigt den Ping in Millisekunden statt Balken", Category.PVP, true);
		}

		public static int color(int ms) {
			return ms < 80 ? 0xFF7EE07E : ms < 150 ? 0xFFFFE066 : ms < 300 ? 0xFFFFA040 : 0xFFFF5555;
		}
	}

	public static final class TotemPops extends Module {
		public final Setting.Bool chat = add(new Setting.Bool("chat", "Im Chat melden", true));
		public static final Map<String, Integer> POPS = new HashMap<>();

		public TotemPops() {
			super("totem_pops", "Totem-Zähler", "Zählt verbrauchte Totems pro Spieler", Category.PVP, true);
		}

		public void popped(Entity entity) {
			if (!enabled || !(entity instanceof Player p)) return;
			String name = p.getGameProfile().name();
			int n = POPS.merge(name, 1, Integer::sum);
			Minecraft mc = Minecraft.getInstance();
			if (chat.value && mc.player != null) mc.player.displayClientMessage(Component.literal(name + Lang.tr(" hat ein Totem verbraucht (") + n + ")").withStyle(ChatFormatting.GOLD), false);
		}

		public void tick(Minecraft mc) {
			if (mc.level == null) POPS.clear();
		}
	}

	public static final class Combat extends Module {
		public static int combo, kills, streak;
		public static double reach;
		public static LivingEntity target;
		public static long targetAt, critAt;
		private static long lastHit;
		private static int lastHurt;
		private static Object lastLevel;
		private static boolean wasDead;
		private static LivingEntity counted;

		public Combat() {
			super("combat_stats", "Kampf-Werte", "Merkt Combo und Reichweite für die HUD-Anzeigen", Category.PVP, true, false);
		}

		public static void hit(Player player, Entity target) {
			AABB box = target.getBoundingBox();
			Vec3 eye = player.getEyePosition();
			double x = Math.max(box.minX, Math.min(eye.x, box.maxX)), y = Math.max(box.minY, Math.min(eye.y, box.maxY)), z = Math.max(box.minZ, Math.min(eye.z, box.maxZ));
			reach = eye.distanceTo(new Vec3(x, y, z));
			long now = System.currentTimeMillis();
			combo = now - lastHit > 2500 ? 1 : combo + 1;
			lastHit = now;
			if (target instanceof LivingEntity living) {
				Combat.target = living;
				targetAt = now;
			}
			if (player.fallDistance > 0 && !player.onGround() && !player.onClimbable() && !player.isInWater() && !player.isPassenger()
				&& !player.hasEffect(MobEffects.BLINDNESS) && !player.isSprinting() && player.getAttackStrengthScale(0.5f) > 0.9f) critAt = now;
		}

		public void tick(Minecraft mc) {
			if (mc.level != lastLevel) {
				lastLevel = mc.level;
				kills = 0;
				streak = 0;
				target = null;
			}
			if (mc.player == null) return;
			boolean dead = mc.player.isDeadOrDying();
			if (dead && !wasDead) streak = 0;
			wasDead = dead;
			if (target != null && target != counted && target.isDeadOrDying() && System.currentTimeMillis() - targetAt < 3000) {
				counted = target;
				if (target instanceof Player) {
					kills++;
					streak++;
				}
				Modules.KILL_EFFECT.killed(target);
			}
			if (mc.player.hurtTime > lastHurt) combo = 0;
			lastHurt = mc.player.hurtTime;
			if (System.currentTimeMillis() - lastHit > 2500) combo = 0;
		}
	}

	public static final class FoodInfo extends Module {
		public FoodInfo() {
			super("food_info", "Essens-Info", "Zeigt im Tooltip, wie viel Hunger und Sättigung ein Essen bringt", Category.GAME, true);
		}

		public void tooltip(ItemStack stack, List<Component> lines) {
			if (!enabled) return;
			FoodProperties food = stack.get(DataComponents.FOOD);
			if (food == null) return;
			String sat = String.format(Locale.GERMANY, "%.1f", food.saturation());
			lines.add(Component.literal("+" + food.nutrition() + Lang.tr(" Hunger, +") + sat + Lang.tr(" Sättigung")).withStyle(ChatFormatting.GOLD));
		}
	}

	public static final class DeathPoint extends Module {
		private boolean dead;

		public DeathPoint() {
			super("death_point", "Todespunkt", "Schreibt dir nach dem Tod die Koordinaten in den Chat", Category.GAME, true);
		}

		public void tick(Minecraft mc) {
			if (mc.player == null) return;
			boolean now = mc.player.isDeadOrDying();
			if (now && !dead) {
				BlockPos p = mc.player.blockPosition();
				String where = mc.player.level().dimension().identifier().getPath().replace('_', ' ');
				mc.player.displayClientMessage(Component.literal(Lang.tr("Gestorben bei ") + p.getX() + " " + p.getY() + " " + p.getZ() + " (" + where + ")").withStyle(ChatFormatting.RED), false);
			}
			dead = now;
		}
	}

	public static final class DayTime extends Module {
		public final Setting.Number hour = add(new Setting.Number("hour", "Uhrzeit", 12, 0, 24, 0.5, " Uhr"));
		public final Setting.Number speed = add(new Setting.Number("speed", "Zeitraffer", 0, 0, 60, 1, "x"));

		public DayTime() {
			super("day_time", "Time Changer", "Eigene Uhrzeit nur bei dir, auf Wunsch im Zeitraffer. Der Server bleibt unverändert", Category.VISUAL, false);
		}

		public long value() {
			long base = Math.round((hour.value - 6) * 1000);
			if (speed.value > 0) base += (long) (System.currentTimeMillis() / 50.0 * speed.value);
			return Math.floorMod(base, 24000L);
		}
	}

	public static final class Particles extends Module {
		public final Setting.Number amount = add(new Setting.Number("amount", "Menge", 50, 0, 90, 10, " %"));

		public Particles() {
			super("particles", "Weniger Partikel", "Zeigt nur einen Teil der Partikel, gut für FPS", Category.PERF, false);
		}

		public boolean skip() {
			return enabled && ThreadLocalRandom.current().nextDouble() * 100 >= amount.value;
		}
	}

	public static final class BackgroundFps extends Module {
		public final Setting.Number limit = add(new Setting.Number("limit", "FPS im Hintergrund", 15, 1, 60, 1, ""));

		public BackgroundFps() {
			super("background_fps", "Hintergrund-FPS", "Weniger FPS, wenn das Fenster nicht im Fokus ist. Spart Strom und Hitze", Category.PERF, true);
		}

		public int apply(int fps) {
			return enabled && !Minecraft.getInstance().isWindowActive() ? Math.min(fps, (int) limit.value) : fps;
		}
	}

	public static final class EntityDistance extends Module {
		public final Setting.Number distance = add(new Setting.Number("distance", "Sichtweite", 48, 16, 128, 8, " Blöcke"));
		public final Setting.Bool players = add(new Setting.Bool("players", "Spieler immer zeigen", true));

		public EntityDistance() {
			super("entity_distance", "Entity-Sichtweite", "Weit entfernte Mobs und Items werden nicht gezeichnet", Category.PERF, false);
		}

		public boolean hide(Entity e, double x, double y, double z) {
			if (!enabled || (players.value && e instanceof Player)) return false;
			double d = distance.value;
			return e.distanceToSqr(x, y, z) > d * d;
		}
	}

	public static final class NoTotemAnimation extends Module {
		public NoTotemAnimation() {
			super("no_totem_anim", "Kein Totem-Bild", "Das große Totem verdeckt nicht mehr die Sicht, wenn es auslöst", Category.PVP, false);
		}

		public boolean hides(ItemStack stack) {
			return enabled && stack.is(Items.TOTEM_OF_UNDYING);
		}
	}

	public static final class HitSound extends Module {
		public final Setting.Choice sound = add(new Setting.Choice("sound", "Klang", 0, "Pling", "Glocke", "Erfahrung", "Klick", "Pfeil"));
		public final Setting.Number pitch = add(new Setting.Number("pitch", "Tonhöhe", 1, 0.5, 2, 0.1, "x"));
		public final Setting.Number volume = add(new Setting.Number("volume", "Lautstärke", 60, 10, 100, 10, " %"));

		public HitSound() {
			super("hit_sound", "Treffer-Sound", "Spielt einen Ton, wenn du jemanden triffst", Category.PVP, false);
		}

		private SoundEvent event() {
			return switch (sound.index) {
				case 1 -> SoundEvents.NOTE_BLOCK_BELL.value();
				case 2 -> SoundEvents.EXPERIENCE_ORB_PICKUP;
				case 3 -> SoundEvents.UI_BUTTON_CLICK.value();
				case 4 -> SoundEvents.ARROW_HIT_PLAYER;
				default -> SoundEvents.NOTE_BLOCK_PLING.value();
			};
		}

		public void hit(Entity target) {
			if (!enabled || !(target instanceof LivingEntity)) return;
			Minecraft.getInstance().getSoundManager().play(SimpleSoundInstance.forUI(event(), (float) pitch.value, (float) (volume.value / 100)));
		}
	}

	public static final class HitParticles extends Module {
		private static final SimpleParticleType[] TYPES = {ParticleTypes.CRIT, ParticleTypes.ENCHANTED_HIT, ParticleTypes.HEART, ParticleTypes.DAMAGE_INDICATOR, ParticleTypes.FLAME};
		public final Setting.Choice type = add(new Setting.Choice("type", "Art", 0, "Krit", "Magie", "Herzen", "Schaden", "Flammen"));
		public final Setting.Number amount = add(new Setting.Number("amount", "Menge", 2, 1, 5, 1, "x"));

		public HitParticles() {
			super("hit_particles", "Treffer-Partikel", "Mehr oder andere Partikel bei jedem Treffer", Category.PVP, false);
		}

		public void hit(Entity target) {
			if (!enabled || !(target instanceof LivingEntity)) return;
			Minecraft mc = Minecraft.getInstance();
			for (int i = 0; i < amount.value; i++) mc.particleEngine.createTrackingEmitter(target, TYPES[type.index]);
		}
	}

	public static final class LowHealth extends Module {
		public final Setting.Number hearts = add(new Setting.Number("hearts", "Ab Herzen", 4, 1, 10, 0.5, ""));
		public final Setting.Bool pulse = add(new Setting.Bool("pulse", "Pulsieren", true));

		public LowHealth() {
			super("low_health", "Leben-Warnung", "Roter Bildschirmrand, wenn du fast tot bist", Category.PVP, false);
		}

		public void draw(GuiGraphics g, Minecraft mc) {
			if (!enabled || mc.player == null || mc.player.isCreative() || mc.player.isSpectator()) return;
			float hp = mc.player.getHealth();
			if (hp <= 0 || hp > hearts.value * 2) return;
			double wave = pulse.value ? 0.5 + 0.5 * Math.sin(System.currentTimeMillis() / 180.0) : 1;
			int alpha = (int) (90 + 80 * wave * (1 - hp / (hearts.value * 2 + 1)));
			int red = (alpha << 24) | 0xD01818;
			int w = g.guiWidth(), h = g.guiHeight(), band = h / 5;
			g.fillGradient(0, 0, w, band, red, 0);
			g.fillGradient(0, h - band, w, h, 0, red);
		}
	}

	public static final class ArmorWarning extends Module {
		private static final EquipmentSlot[] SLOTS = {EquipmentSlot.HEAD, EquipmentSlot.CHEST, EquipmentSlot.LEGS, EquipmentSlot.FEET};
		private static final String[] NAMES = {"Helm", "Brustpanzer", "Hose", "Schuhe"};
		public final Setting.Number percent = add(new Setting.Number("percent", "Ab Haltbarkeit", 10, 5, 50, 5, " %"));
		private final boolean[] warned = new boolean[4];

		public ArmorWarning() {
			super("armor_warning", "Rüstungs-Warnung", "Warnt mit Ton, bevor deine Rüstung kaputtgeht", Category.PVP, true);
		}

		public void tick(Minecraft mc) {
			if (mc.player == null) return;
			for (int i = 0; i < 4; i++) {
				ItemStack s = mc.player.getItemBySlot(SLOTS[i]);
				boolean low = s.isDamageableItem() && (s.getMaxDamage() - s.getDamageValue()) * 100 < s.getMaxDamage() * percent.value;
				if (low && !warned[i]) {
					int left = (int) Math.ceil((s.getMaxDamage() - s.getDamageValue()) * 100.0 / s.getMaxDamage());
					mc.gui.setOverlayMessage(Component.literal(NAMES[i] + Lang.tr(" fast kaputt, ") + left + " %").withStyle(ChatFormatting.RED), false);
					mc.getSoundManager().play(SimpleSoundInstance.forUI(SoundEvents.NOTE_BLOCK_BELL.value(), 0.6f, 0.8f));
				}
				warned[i] = low;
			}
		}
	}

	public static final class MenuFps extends Module {
		public final Setting.Number limit = add(new Setting.Number("limit", "FPS in Menüs", 60, 15, 120, 5, ""));

		public MenuFps() {
			super("menu_fps", "Menü-FPS", "Weniger FPS, solange Inventar oder ein Menü offen ist", Category.PERF, false);
		}

		public int apply(int fps) {
			Minecraft mc = Minecraft.getInstance();
			return enabled && mc.level != null && mc.screen != null && !(mc.screen instanceof ChatScreen) ? Math.min(fps, (int) limit.value) : fps;
		}
	}

	public static final class NoClouds extends Module {
		public NoClouds() {
			super("no_clouds", "Keine Wolken", "Wolken werden nicht gezeichnet", Category.PERF, false);
		}
	}

	public static final class NoShadows extends Module {
		public NoShadows() {
			super("no_shadows", "Keine Schatten", "Keine runden Schatten unter Mobs und Spielern", Category.PERF, false);
		}
	}

	public static final class NoBreakParticles extends Module {
		public NoBreakParticles() {
			super("no_break_particles", "Keine Abbau-Partikel", "Keine Splitter beim Abbauen von Blöcken", Category.PERF, false);
		}
	}

	public static final class BlockEntityDistance extends Module {
		public final Setting.Number distance = add(new Setting.Number("distance", "Sichtweite", 48, 16, 128, 8, " Blöcke"));

		public BlockEntityDistance() {
			super("block_entity_distance", "Kisten-Sichtweite", "Kisten, Schilder und Banner weit weg werden nicht gezeichnet", Category.PERF, false);
		}

		public boolean hide(BlockPos pos) {
			if (!enabled) return false;
			Vec3 cam = Minecraft.getInstance().gameRenderer.getMainCamera().position();
			return pos.distToCenterSqr(cam) > distance.value * distance.value;
		}
	}

	public static final class NoVignette extends Module {
		public NoVignette() {
			super("no_vignette", "Keine Vignette", "Kein dunkler Rand am Bildschirm", Category.VISUAL, false);
		}
	}

	public static final class KillEffect extends Module {
		private static final SimpleParticleType[] TYPES = {null, ParticleTypes.TOTEM_OF_UNDYING, ParticleTypes.SOUL, ParticleTypes.HEART, ParticleTypes.FIREWORK};
		private static int nextId = -1_000_000;
		public final Setting.Choice effect = add(new Setting.Choice("effect", "Effekt", 0, "Blitz", "Totem", "Seelen", "Herzen", "Feuerwerk"));
		public final Setting.Choice sound = add(new Setting.Choice("sound", "Klang", 0, "Passend", "Level-Up", "Pling", "Aus"));
		public final Setting.Bool mobs = add(new Setting.Bool("mobs", "Auch bei Mobs", false));

		public KillEffect() {
			super("kill_effect", "Kill-Effekt", "Blitz, Totem-Wirbel oder Feuerwerk, wenn dein Gegner stirbt", Category.PVP, false);
		}

		public void killed(LivingEntity e) {
			Minecraft mc = Minecraft.getInstance();
			if (!enabled || mc.level == null || (!mobs.value && !(e instanceof Player))) return;
			if (effect.index == 0) {
				LightningBolt bolt = EntityType.LIGHTNING_BOLT.create(mc.level, EntitySpawnReason.TRIGGERED);
				if (bolt != null) {
					bolt.setId(nextId--);
					bolt.setVisualOnly(true);
					bolt.snapTo(e.getX(), e.getY(), e.getZ());
					mc.level.addEntity(bolt);
				}
			} else {
				mc.particleEngine.createTrackingEmitter(e, TYPES[effect.index], 30);
			}
			SoundEvent event = switch (sound.index) {
				case 0 -> effect.index == 0 ? null : effect.index == 1 ? SoundEvents.TOTEM_USE : SoundEvents.PLAYER_LEVELUP;
				case 1 -> SoundEvents.PLAYER_LEVELUP;
				case 2 -> SoundEvents.NOTE_BLOCK_PLING.value();
				default -> null;
			};
			if (event != null) mc.getSoundManager().play(SimpleSoundInstance.forUI(event, 1f, 0.7f));
		}
	}

	public static final class CritIndicator extends Module {
		public final Setting.Choice color = add(new Setting.Choice("color", "Farbe", 5, COLOR_NAMES));

		public CritIndicator() {
			super("crit_indicator", "Krit-Anzeige", "Zeigt kurz \"Krit!\" unter dem Fadenkreuz, wenn dein Schlag kritisch war", Category.PVP, false);
		}

		public void draw(GuiGraphics g, Minecraft mc) {
			long age = System.currentTimeMillis() - Combat.critAt;
			if (!enabled || age > 700 || mc.player == null) return;
			int alpha = (int) (255 * (1 - age / 700.0 * 0.85));
			String s = "Krit!";
			int x = g.guiWidth() / 2 - Draw.width(s, false) / 2, y = g.guiHeight() / 2 + 14 - (int) (age / 140);
			Draw.string(g, s, x, y, (alpha << 24) | (color(color) & 0xFFFFFF), false, true);
		}
	}

	public static final class ItemView extends Module {
		public final Setting.Number size = add(new Setting.Number("size", "Größe", 1, 0.4, 1.5, 0.05, "x"));
		public final Setting.Number x = add(new Setting.Number("x", "Links/Rechts", 0, -0.6, 0.6, 0.05, ""));
		public final Setting.Number y = add(new Setting.Number("y", "Hoch/Runter", 0, -0.6, 0.6, 0.05, ""));
		public final Setting.Number z = add(new Setting.Number("z", "Vor/Zurück", 0, -0.6, 0.6, 0.05, ""));

		public ItemView() {
			super("item_view", "Item-Ansicht", "Größe und Position vom Item in deiner Hand", Category.PVP, false);
		}

		public void apply(PoseStack pose, HumanoidArm arm) {
			if (!enabled) return;
			float side = arm == HumanoidArm.RIGHT ? 1 : -1;
			pose.translate(side * (float) x.value, (float) y.value, (float) -z.value);
			float s = (float) size.value;
			pose.scale(s, s, s);
		}
	}

	public static final class SwingSpeed extends Module {
		public final Setting.Number speed = add(new Setting.Number("speed", "Tempo", 1.5, 0.5, 3, 0.1, "x"));

		public SwingSpeed() {
			super("swing_speed", "Schlag-Animation", "Schnellere oder langsamere Schwing-Animation, nur bei dir", Category.PVP, false);
		}

		public int apply(Object entity, int ticks) {
			return enabled && entity == Minecraft.getInstance().player ? Math.max(1, (int) Math.round(ticks / speed.value)) : ticks;
		}
	}

	public static final class AutoGg extends Module {
		private static final String[] TRIGGERS = {"winner", "won the game", "1st killer", "victory!", "game over", "hat gewonnen", "gewinner", "sieger", "spiel vorbei", "hat das spiel gewonnen"};
		private static final String[] TEXTS = {"gg", "GG", "gg wp", "Gut gespielt"};
		public final Setting.Choice text = add(new Setting.Choice("text", "Nachricht", 0, TEXTS));
		private long sendAt, lastSent;

		public AutoGg() {
			super("auto_gg", "Auto-GG", "Schreibt gg in den Chat, wenn eine Runde vorbei ist", Category.PVP, false);
		}

		public void message(Component message) {
			if (!enabled) return;
			String s = message.getString().toLowerCase(Locale.ROOT);
			long now = System.currentTimeMillis();
			if (now - lastSent < 15000 || sendAt != 0) return;
			for (String t : TRIGGERS) {
				if (s.contains(t)) {
					sendAt = now + 800;
					return;
				}
			}
		}

		public void tick(Minecraft mc) {
			if (sendAt == 0 || System.currentTimeMillis() < sendAt) return;
			sendAt = 0;
			if (mc.player == null || mc.getConnection() == null) return;
			lastSent = System.currentTimeMillis();
			mc.getConnection().sendChat(TEXTS[text.index]);
		}
	}

	public static final class ClearView extends Module {
		public final Setting.Number lava = add(new Setting.Number("lava", "Sicht in Lava", 16, 2, 48, 1, " Blöcke"));
		public final Setting.Number water = add(new Setting.Number("water", "Sicht unter Wasser", 96, 16, 256, 8, " Blöcke"));

		public ClearView() {
			super("clear_view", "Klare Sicht", "Weniger Nebel in Lava und unter Wasser", Category.PVP, false);
		}
	}

	public static final class Scoreboard extends Module {
		public final Setting.Bool numbers = add(new Setting.Bool("numbers", "Rote Zahlen ausblenden", true));
		public final Setting.Bool hide = add(new Setting.Bool("hide", "Ganz ausblenden", false));

		public Scoreboard() {
			super("scoreboard", "Scoreboard", "Rote Zahlen weg oder Scoreboard komplett aus", Category.PVP, false);
		}
	}
}
