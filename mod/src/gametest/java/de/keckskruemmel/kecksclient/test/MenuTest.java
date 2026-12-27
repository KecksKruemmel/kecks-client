package de.keckskruemmel.kecksclient.test;

import de.keckskruemmel.kecksclient.gui.ClickGui;
import de.keckskruemmel.kecksclient.gui.HudEditor;
import de.keckskruemmel.kecksclient.gui.PackScreen;
import net.minecraft.client.CameraType;
import de.keckskruemmel.kecksclient.module.Module;
import de.keckskruemmel.kecksclient.module.Modules;
import de.keckskruemmel.kecksclient.module.Profiles;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.loader.api.FabricLoader;

import java.io.IOException;
import java.nio.file.Files;

public final class MenuTest implements FabricClientGameTest {
	@Override
	public void runTest(ClientGameTestContext context) {
		for (Module m : Modules.ALL) {
			if (m.id.equals("cps") || m.id.equals("armor") || m.id.equals("clock") || m.id.equals("direction")) m.setEnabled(true);
		}
		try (TestSingleplayerContext sp = context.worldBuilder().create()) {
			//#if mc>=26.4
			sp.getConnection().waitForChunksRender();
			//#elif modern
			sp.getClientLevel().waitForChunksRender();
			//#else
			sp.getClientWorld().waitForChunksRender();
			//#endif
			sp.getServer().runCommand("time set 18000");
			sp.getServer().runCommand("item replace entity @a armor.chest with minecraft:diamond_chestplate");
			sp.getServer().runCommand("item replace entity @a armor.head with minecraft:iron_helmet");
			sp.getServer().runCommand("item replace entity @a weapon.mainhand with minecraft:diamond_sword");
			context.waitTicks(20);
			context.takeScreenshot("kecks_hud");
			for (Module m : Modules.ALL) {
				if (m.id.equals("effects") || m.id.equals("look_info") || m.id.equals("totems") || m.id.equals("durability") || m.id.equals("saturation")) m.setEnabled(true);
			}
			Modules.CROSSHAIR.setEnabled(true);
			Modules.CROSSHAIR.shape.index = 2;
			Modules.TARGET_OUTLINE.setEnabled(true);
			sp.getServer().runCommand("execute as @p run tp @s ~ ~ ~ 0 10");
			sp.getServer().runCommand("execute at @p run summon cow ~ ~ ~2.5 {NoAI:1b}");
			sp.getServer().runCommand("effect give @p minecraft:speed 120 1");
			sp.getServer().runCommand("give @p minecraft:totem_of_undying 2");
			context.waitTicks(30);
			context.takeScreenshot("kecks_own_modules");
			for (Module m : Modules.ALL) {
				if (m.id.equals("supplies") || m.id.equals("cooldowns")) m.setEnabled(true);
			}
			sp.getServer().runCommand("give @p minecraft:arrow 48");
			sp.getServer().runCommand("give @p minecraft:golden_apple 6");
			sp.getServer().runCommand("item replace entity @p hotbar.1 with minecraft:ender_pearl 16");
			context.waitTicks(5);
			context.runOnClient(mc -> mc.player.getCooldowns().addCooldown(new net.minecraft.world.item.ItemStack(net.minecraft.world.item.Items.ENDER_PEARL), 400));
			Modules.LOW_HEALTH.setEnabled(true);
			Modules.LOW_HEALTH.hearts.value = 10;
			Modules.LOW_HEALTH.pulse.value = false;
			Modules.NO_CLOUDS.setEnabled(true);
			Modules.NO_SHADOWS.setEnabled(true);
			Modules.STYLE.shape.index = 3;
			Modules.STYLE.border.index = 2;
			Modules.STYLE.bar.value = true;
			Modules.STYLE.fill.index = 1;
			context.waitTicks(5);
			context.takeScreenshot("kecks_box_pill");
			Modules.LOW_HEALTH.setEnabled(false);
			Modules.STYLE.shape.index = 2;
			Modules.STYLE.border.index = 1;
			Modules.STYLE.bar.value = false;
			Modules.STYLE.fill.index = 3;
			Modules.STYLE.padding.value = 5;
			context.waitTicks(5);
			context.takeScreenshot("kecks_box_round");
			for (Module m : Modules.ALL) {
				if (m.id.equals("target_hud") || m.id.equals("kills")) m.setEnabled(true);
				if (m.id.equals("supplies") || m.id.equals("cooldowns")) m.setEnabled(false);
			}
			Modules.KILL_EFFECT.setEnabled(true);
			Modules.KILL_EFFECT.mobs.value = true;
			Modules.CRIT_INDICATOR.setEnabled(true);
			Modules.ITEM_VIEW.setEnabled(true);
			Modules.ITEM_VIEW.size.value = 0.6;
			Modules.SCOREBOARD.setEnabled(true);
			Modules.DAY_TIME.setEnabled(true);
			Modules.DAY_TIME.hour.value = 9;
			Modules.NO_RAIN.setEnabled(true);
			Modules.NO_RAIN.mode.index = 1;
			sp.getServer().runCommand("kill @e[type=cow]");
			sp.getServer().runCommand("scoreboard objectives add kecks dummy \"Kecks PvP\"");
			sp.getServer().runCommand("scoreboard objectives setdisplay sidebar kecks");
			sp.getServer().runCommand("scoreboard players set Kills kecks 7");
			sp.getServer().runCommand("scoreboard players set Tode kecks 2");
			sp.getServer().runCommand("execute at @p run summon zombie ~ ~ ~2.5 {NoAI:1b,Health:1f}");
			context.waitTicks(15);
			context.runOnClient(mc -> {
				for (net.minecraft.world.entity.Entity e : mc.level.entitiesForRendering()) {
					if (e.getType() == net.minecraft.world.entity.EntityType.ZOMBIE) {
						mc.gameMode.attack(mc.player, e);
						de.keckskruemmel.kecksclient.module.Extras.Combat.critAt = System.currentTimeMillis();
						break;
					}
				}
			});
			context.waitTicks(4);
			context.takeScreenshot("kecks_pvp_kill");
			context.waitTicks(40);
			context.takeScreenshot("kecks_pvp_world");
			if (de.keckskruemmel.kecksclient.module.Extras.Combat.target == null) throw new AssertionError("attack not registered");
			Modules.ITEM_VIEW.setEnabled(false);
			Modules.DAY_TIME.setEnabled(false);
			Modules.NO_RAIN.setEnabled(false);
			Modules.SCOREBOARD.setEnabled(false);
			Modules.FULLBRIGHT.setEnabled(true);
			context.waitTicks(5);
			context.takeScreenshot("kecks_fullbright");
			Modules.FULLBRIGHT.setEnabled(false);
			context.setScreen(() -> ClickGui.open(Module.Category.HUD, null));
			context.waitTicks(5);
			context.takeScreenshot("kecks_menu_hud");
			context.setScreen(() -> ClickGui.open(Module.Category.GAME, Modules.ZOOM));
			context.waitTicks(5);
			context.takeScreenshot("kecks_menu_game");
			context.setScreen(() -> ClickGui.open(Module.Category.CLIENT, Modules.STYLE));
			context.waitTicks(5);
			context.takeScreenshot("kecks_menu_client");
			Modules.STYLE.shape.index = 1;
			Modules.STYLE.border.index = 0;
			Modules.STYLE.fill.index = 0;
			Modules.STYLE.padding.value = 3;
			Modules.NO_CLOUDS.setEnabled(false);
			Modules.NO_SHADOWS.setEnabled(false);
			context.setScreen(HudEditor::new);
			context.waitTicks(5);
			context.takeScreenshot("kecks_hud_editor");
			context.setScreen(() -> ClickGui.open(Module.Category.PVP, Modules.CROSSHAIR));
			context.waitTicks(5);
			context.takeScreenshot("kecks_menu_pvp");
			context.setScreen(() -> ClickGui.open(Module.Category.PERF, null));
			context.waitTicks(5);
			context.takeScreenshot("kecks_menu_perf");
			for (Module m : Modules.ALL) {
				if (m.id.equals("memory") || m.id.equals("session") || m.id.equals("health") || m.id.equals("item_count") || m.id.equals("light")) m.setEnabled(true);
			}
			Modules.HITBOXES.setEnabled(true);
			Modules.CHAT_TIME.setEnabled(true);
			context.setScreen(() -> null);
			sp.getServer().runCommand("tellraw @a \"Hallo Welt\"");
			context.waitTicks(30);
			context.takeScreenshot("kecks_new_hud");
			for (Module m : Modules.ALL) {
				if (m.id.equals("inventory_hud") || m.id.equals("nick_hider") || m.id.equals("damage_numbers") || m.id.equals("chunk_borders") || m.id.equals("block_outline") || m.id.equals("item_physics")) m.setEnabled(true);
			}
			sp.getServer().runCommand("execute as @p run tp @s ~ ~ ~ -90 8");
			for (String it : new String[] {"stone 64", "oak_log 32", "cobblestone 64", "bread 12", "gold_ingot 9", "emerald 5", "torch 40", "arrow 20", "redstone 30", "coal 22", "dirt 64", "sand 16"}) sp.getServer().runCommand("give @p " + it);
			sp.getServer().runCommand("execute as @p at @p run summon item ~2 ~ ~ {Item:{id:\"minecraft:diamond\",count:3}}");
			sp.getServer().runCommand("execute as @p at @p run summon item ~2.6 ~ ~0.7 {Item:{id:\"minecraft:iron_sword\",count:1}}");
			sp.getServer().runCommand("execute as @p at @p run summon zombie ~5 ~ ~ {NoAI:1b,Silent:1b,Health:100f,attributes:[{id:\"minecraft:max_health\",base:100}]}");
			sp.getServer().runCommand("tellraw @a \"Hallo Player0\"");
			sp.getServer().runCommand("execute as @p run say Player0 im Chat");
			context.waitTicks(40);
			sp.getServer().runCommand("execute as @p at @p run damage @e[type=zombie,limit=1,sort=nearest] 7");
			context.waitTicks(5);
			context.takeScreenshot("kecks_more_modules");
			context.runOnClient(c -> {
				for (Module m : Modules.ALL) {
					if (m.id.equals("inventory_hud") || m.id.equals("nick_hider") || m.id.equals("damage_numbers") || m.id.equals("chunk_borders") || m.id.equals("block_outline") || m.id.equals("item_physics")) m.setEnabled(false);
				}
			});
			context.runOnClient(c -> Modules.HITBOXES.setEnabled(false));
			Modules.MENU.language.index = 1;
			context.setScreen(() -> ClickGui.open(Module.Category.HUD, null).search("licht"));
			context.waitTicks(5);
			context.takeScreenshot("kecks_menu_search");
			Modules.MENU.language.index = 2;
			context.setScreen(() -> ClickGui.open(Module.Category.PVP, Modules.CROSSHAIR));
			context.waitTicks(10);
			context.takeScreenshot("kecks_menu_english");
			Modules.MENU.language.index = 3;
			context.setScreen(() -> ClickGui.open(Module.Category.GAME, Modules.FREELOOK));
			context.waitTicks(10);
			context.takeScreenshot("kecks_menu_french");
			Modules.MENU.language.index = 5;
			context.setScreen(() -> ClickGui.open(Module.Category.VISUAL, Modules.NAMETAG));
			context.waitTicks(10);
			context.takeScreenshot("kecks_menu_polish");
			Modules.MENU.language.index = 0;
			boolean fpsBefore = Modules.FULLBRIGHT.enabled;
			Modules.FULLBRIGHT.setEnabled(false);
			Modules.CROSSHAIR.setEnabled(true);
			if (!Profiles.save("Test Eins")) throw new AssertionError("profile save");
			String code = Profiles.export();
			Modules.FULLBRIGHT.setEnabled(true);
			Modules.CROSSHAIR.setEnabled(false);
			context.runOnClient(c -> c.options.save());
			try {
				if (!Files.readString(FabricLoader.getInstance().getGameDir().resolve("options.txt")).contains("gamma:")) throw new AssertionError("gamma lost");
			} catch (IOException e) {
				throw new AssertionError(e);
			}
			if (!Profiles.load("Test Eins") || Modules.FULLBRIGHT.enabled || !Modules.CROSSHAIR.enabled) throw new AssertionError("profile load");
			Modules.FULLBRIGHT.setEnabled(true);
			Modules.CROSSHAIR.setEnabled(false);
			if (!Profiles.importCode(code, "Test Zwei") || Modules.FULLBRIGHT.enabled || !Modules.CROSSHAIR.enabled) throw new AssertionError("profile import");
			if (Profiles.importCode("KECKS1:bad", "") || Profiles.importCode("hallo", "")) throw new AssertionError("bad code accepted");
			context.setScreen(() -> new de.keckskruemmel.kecksclient.gui.ProfilesScreen(null));
			context.waitTicks(10);
			context.takeScreenshot("kecks_profiles");
			Profiles.delete("Test Eins");
			Profiles.delete("Test Zwei");
			Modules.FULLBRIGHT.setEnabled(fpsBefore);
			try {
				Modules.COSMETICS.setEnabled(true);
				Modules.COSMETICS.select("himbeere");
				context.setScreen(() -> new de.keckskruemmel.kecksclient.gui.CosmeticsScreen(null));
				context.waitTicks(20);
				context.takeScreenshot("kecks_cosmetics");
				context.setScreen(() -> null);
				context.runOnClient(c -> c.options.setCameraType(CameraType.THIRD_PERSON_FRONT));
				sp.getServer().runCommand("execute as @p run tp @s ~ ~ ~ 180 10");
				context.waitTicks(30);
				context.takeScreenshot("kecks_cape_front");
				context.runOnClient(c -> c.options.setCameraType(CameraType.THIRD_PERSON_BACK));
				context.waitTicks(20);
				context.takeScreenshot("kecks_cape_back");
				for (int w = 1; w <= 3; w++) {
					Modules.COSMETICS.wings.index = w;
					Modules.COSMETICS.select("");
					context.waitTicks(10);
					context.takeScreenshot("kecks_wings_" + w);
				}
				Modules.COSMETICS.wings.index = 0;
				context.runOnClient(c -> c.options.setCameraType(CameraType.THIRD_PERSON_FRONT));
				for (int e = 0; e < 3; e++) {
					Modules.COSMETICS.emote.index = e;
					context.runOnClient(c -> Modules.COSMETICS.startEmote(c));
					context.waitTicks(22);
					context.takeScreenshot("kecks_emote_" + e);
					context.waitTicks(60);
				}
				context.runOnClient(c -> c.options.setCameraType(CameraType.FIRST_PERSON));
			} finally {
				Modules.COSMETICS.select("");
				Modules.COSMETICS.wings.index = 0;
			}
			context.setScreen(() -> null);
		}
		if (System.getenv("KECKS_SHOWCASE") != null) showcase(context);
	}

	private static void showcase(ClientGameTestContext context) {
		context.runOnClient(c -> c.getWindow().setWindowed(1600, 900));
		for (Module m : Modules.ALL) {
			if (m.id.equals("biome")) m.setEnabled(true);
		}
		try (TestSingleplayerContext sp = context.worldBuilder()
				.setUseConsistentSettings(false)
				.adjustSettings(s -> {
					s.setWorldType(s.getNormalPresetList().get(0));
					s.setSeed(System.getenv("KECKS_SHOWCASE"));
				})
				.create()) {
			//#if mc>=26.4
			sp.getConnection().waitForChunksRender();
			//#elif modern
			sp.getClientLevel().waitForChunksRender();
			//#else
			sp.getClientWorld().waitForChunksRender();
			//#endif
			context.runOnClient(c -> c.options.renderDistance().set(12));
			sp.getServer().runCommand("time set 1500");
			sp.getServer().runCommand("weather clear");
			sp.getServer().runCommand("item replace entity @a armor.chest with minecraft:diamond_chestplate");
			sp.getServer().runCommand("item replace entity @a armor.head with minecraft:iron_helmet");
			sp.getServer().runCommand("item replace entity @a weapon.mainhand with minecraft:diamond_sword");
			sp.getServer().runCommand("gamemode creative @a");
			sp.getServer().runCommand("execute as @a at @s run tp @s ~ ~" + System.getenv().getOrDefault("KECKS_RISE", "20") + " ~ " + System.getenv().getOrDefault("KECKS_YAW", "135") + " " + System.getenv().getOrDefault("KECKS_PITCH", "12"));
			context.waitTicks(5);
			context.runOnClient(c -> {
				c.player.getAbilities().flying = true;
				c.player.onUpdateAbilities();
			});
			context.waitTicks(240);
			context.runOnClient(c -> {
				c.getToastManager().clear();
				c.gui.getChat().clearMessages(false);
			});
			context.waitTicks(10);
			context.takeScreenshot("showcase_hud");
			context.setScreen(() -> ClickGui.open(Module.Category.HUD, null));
			context.waitTicks(10);
			context.takeScreenshot("showcase_menu");
			context.setScreen(() -> ClickGui.open(Module.Category.CLIENT, Modules.STYLE));
			context.waitTicks(10);
			context.takeScreenshot("showcase_client");
			context.setScreen(HudEditor::new);
			context.waitTicks(10);
			context.takeScreenshot("showcase_editor");
			pvp(context, sp);
			context.setScreen(() -> null);
			context.runOnClient(c -> c.options.setCameraType(CameraType.THIRD_PERSON_BACK));
			context.waitTicks(10);
			context.takeScreenshot("showcase_nametag");
			context.runOnClient(c -> c.options.setCameraType(CameraType.FIRST_PERSON));
			context.setScreen(() -> new PackScreen(null));
			context.waitTicks(80);
			context.takeScreenshot("showcase_packs");
			String installed = context.computeOnClient(c -> {
				try {
					PackScreen screen = (PackScreen) c.screen;
					java.lang.reflect.Field field = PackScreen.class.getDeclaredField("results");
					field.setAccessible(true);
					@SuppressWarnings("unchecked") java.util.List<Object> results = (java.util.List<Object>) field.get(screen);
					Object pick = results.stream().filter(r -> r.toString().contains("Low On Fire")).findFirst().orElse(results.get(0));
					java.lang.reflect.Method download = PackScreen.class.getDeclaredMethod("download", pick.getClass());
					download.setAccessible(true);
					download.invoke(screen, pick);
					return pick.toString();
				} catch (ReflectiveOperationException e) {
					throw new AssertionError(e);
				}
			});
			context.waitTicks(200);
			context.takeScreenshot("showcase_packs_done");
			context.runOnClient(c -> c.screen.onClose());
			context.waitTicks(200);
			boolean active = context.computeOnClient(c -> c.getResourcePackRepository().getSelectedIds().stream().anyMatch(id -> id.startsWith("file/")));
			if (!active) throw new AssertionError("pack not active: " + installed);
			context.setScreen(() -> null);
			Modules.MENU.theme.index = 2;
			context.setScreen(() -> ClickGui.open(Module.Category.VISUAL, Modules.NAMETAG));
			context.waitTicks(10);
			context.takeScreenshot("showcase_theme_light");
			Modules.MENU.theme.index = 3;
			context.setScreen(() -> ClickGui.open(Module.Category.CLIENT, Modules.MENU));
			context.waitTicks(10);
			context.takeScreenshot("showcase_theme_mint");
			Modules.MENU.theme.index = 0;
			context.setScreen(() -> null);
		}
	}

	private static void pvp(ClientGameTestContext context, TestSingleplayerContext sp) {
		String yaw = System.getenv().getOrDefault("KECKS_YAW", "135");
		context.setScreen(() -> null);
		sp.getServer().runCommand("gamemode survival @a");
		sp.getServer().runCommand("effect give @a minecraft:resistance 600 4 true");
		context.runOnClient(c -> {
			c.player.getAbilities().flying = false;
			c.player.onUpdateAbilities();
		});
		sp.getServer().runCommand("execute at @p run fill ~-4 ~-1 ~-4 ~4 ~-1 ~4 minecraft:grass_block");
		sp.getServer().runCommand("execute at @p run fill ~-4 ~ ~-4 ~4 ~3 ~4 minecraft:air");
		sp.getServer().runCommand("execute as @p at @s run tp @s ~ ~ ~ " + yaw + " 6");
		context.waitTicks(30);
		sp.getServer().runCommand("kill @e[type=!player]");
		sp.getServer().runCommand("execute as @p at @s rotated ~ 0 positioned ^ ^ ^3 run summon zombie ~ ~ ~ {NoAI:1b,PersistenceRequired:1b,Health:14f,equipment:{head:{id:\"minecraft:iron_helmet\"},chest:{id:\"minecraft:iron_chestplate\"},legs:{id:\"minecraft:iron_leggings\"},feet:{id:\"minecraft:iron_boots\"},mainhand:{id:\"minecraft:iron_sword\"}}}");
		context.waitTicks(5);
		sp.getServer().runCommand("execute as @e[type=zombie] at @s run tp @s ~ ~ ~ facing entity @p eyes");
		sp.getServer().runCommand("execute as @p at @s anchored eyes run tp @s ~ ~ ~ facing entity @e[type=zombie,limit=1,sort=nearest] eyes");
		for (Module m : Modules.ALL) {
			if (m.id.equals("target_hud") || m.id.equals("combo") || m.id.equals("reach") || m.id.equals("kills")) m.setEnabled(true);
			if (m.id.equals("totems") || m.id.equals("effects") || m.id.equals("saturation") || m.id.equals("durability") || m.id.equals("look_info")) m.setEnabled(false);
		}
		Modules.CROSSHAIR.setEnabled(true);
		Modules.CROSSHAIR.shape.index = 2;
		Modules.TARGET_OUTLINE.setEnabled(true);
		Modules.CRIT_INDICATOR.setEnabled(true);
		Modules.KILL_EFFECT.setEnabled(true);
		Modules.KILL_EFFECT.mobs.value = true;
		context.waitTicks(20);
		hit(context);
		context.waitTicks(14);
		hit(context);
		context.waitTicks(6);
		context.runOnClient(c -> {
			c.getToastManager().clear();
			c.gui.getChat().clearMessages(false);
		});
		context.waitTicks(2);
		context.takeScreenshot("showcase_pvp");
		context.setScreen(() -> ClickGui.open(Module.Category.PVP, Modules.KILL_EFFECT));
		context.waitTicks(10);
		context.takeScreenshot("showcase_pvp_menu");
		context.setScreen(() -> null);
		sp.getServer().runCommand("data merge entity @e[type=zombie,limit=1] {Health:1f}");
		context.waitTicks(12);
		hit(context);
		context.waitTicks(5);
		context.runOnClient(c -> c.gui.getChat().clearMessages(false));
		context.takeScreenshot("showcase_kill");
		context.waitTicks(40);
	}

	private static void hit(ClientGameTestContext context) {
		context.runOnClient(c -> {
			net.minecraft.world.entity.Entity best = null;
			for (net.minecraft.world.entity.Entity e : c.level.entitiesForRendering()) {
				if (e.getType() == net.minecraft.world.entity.EntityType.ZOMBIE && e.isAlive() && (best == null || e.distanceToSqr(c.player) < best.distanceToSqr(c.player))) best = e;
			}
			if (best == null) throw new AssertionError("no zombie");
			c.gameMode.attack(c.player, best);
			c.player.swing(net.minecraft.world.InteractionHand.MAIN_HAND);
			de.keckskruemmel.kecksclient.module.Extras.Combat.critAt = System.currentTimeMillis();
		});
	}
}
