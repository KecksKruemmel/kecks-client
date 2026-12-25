package de.keckskruemmel.kecksclient;

import com.mojang.blaze3d.platform.InputConstants;
import de.keckskruemmel.kecksclient.gui.ClickGui;
import de.keckskruemmel.kecksclient.gui.Lang;
import de.keckskruemmel.kecksclient.hud.HudModule;
import de.keckskruemmel.kecksclient.module.Module;
import de.keckskruemmel.kecksclient.module.Modules;
import de.keckskruemmel.kecksclient.module.Extras;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.item.v1.ItemTooltipCallback;
import net.fabricmc.fabric.api.client.message.v1.ClientReceiveMessageEvents;
import net.fabricmc.fabric.api.event.player.AttackEntityCallback;
import net.minecraft.world.InteractionResult;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.resources.Identifier;
import org.lwjgl.glfw.GLFW;

public final class KecksClient implements ClientModInitializer {
	public static final KeyMapping.Category CATEGORY = KeyMapping.Category.register(Identifier.fromNamespaceAndPath("kecksclient", "main"));
	public static KeyMapping MENU;
	public static KeyMapping ZOOM;
	public static KeyMapping FREELOOK;
	public static KeyMapping EMOTE;

	@Override
	public void onInitializeClient() {
		Modules.load();
		MENU = KeyBindingHelper.registerKeyBinding(new KeyMapping("key.kecksclient.menu", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_RIGHT_SHIFT, CATEGORY));
		FREELOOK = KeyBindingHelper.registerKeyBinding(new KeyMapping("key.kecksclient.freelook", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_LEFT_ALT, CATEGORY));
		EMOTE = KeyBindingHelper.registerKeyBinding(new KeyMapping("key.kecksclient.emote", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_V, CATEGORY));
		ZOOM = KeyBindingHelper.registerKeyBinding(new KeyMapping("key.kecksclient.zoom", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_C, CATEGORY));
		ClientTickEvents.END_CLIENT_TICK.register(mc -> {
			while (MENU.consumeClick()) {
				if (mc.screen == null) mc.setScreen(new ClickGui());
			}
			Lang.refresh();
			Modules.tick(mc);
		});
		AttackEntityCallback.EVENT.register((player, level, hand, entity, hit) -> {
			if (level.isClientSide()) {
				Extras.Combat.hit(player, entity);
				Modules.HIT_SOUND.hit(entity);
				Modules.HIT_PARTICLES.hit(entity);
			}
			return InteractionResult.PASS;
		});
		ClientReceiveMessageEvents.GAME.register((message, overlay) -> {
			if (!overlay) Modules.AUTO_GG.message(message);
		});
		ClientReceiveMessageEvents.MODIFY_GAME.register((message, overlay) -> overlay ? message : Modules.CHAT_TIME.stamp(Modules.NICK_HIDER.hide(message)));
		ItemTooltipCallback.EVENT.register((stack, context, flag, lines) -> {
			Modules.FOOD_INFO.tooltip(stack, lines);
			Modules.DURABILITY_TIP.tooltip(stack, lines);
		});
		HudElementRegistry.addLast(Identifier.fromNamespaceAndPath("kecksclient", "hud"), (graphics, delta) -> {
			Minecraft mc = Minecraft.getInstance();
			if (mc.options.hideGui || mc.player == null) return;
			int w = graphics.guiWidth(), h = graphics.guiHeight();
			Modules.LOW_HEALTH.draw(graphics, mc);
			Modules.CRIT_INDICATOR.draw(graphics, mc);
			Modules.DAMAGE_NUMBERS.draw(graphics, mc, delta.getGameTimeDeltaPartialTick(false));
			HudModule.beginFrame();
			for (Module m : Modules.ALL) {
				if (m instanceof HudModule hud && hud.enabled) hud.render(graphics, mc, w, h);
			}
		});
	}
}
