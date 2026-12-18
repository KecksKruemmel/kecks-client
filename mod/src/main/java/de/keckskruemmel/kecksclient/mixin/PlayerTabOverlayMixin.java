package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Extras;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.PlayerTabOverlay;
import net.minecraft.client.multiplayer.PlayerInfo;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(PlayerTabOverlay.class)
public abstract class PlayerTabOverlayMixin {
	@Inject(method = "renderPingIcon", at = @At("HEAD"), cancellable = true)
	private void kecksclient$pingNumber(GuiGraphics g, int width, int x, int y, PlayerInfo info, CallbackInfo ci) {
		if (!Modules.PING_NUMBERS.enabled) return;
		ci.cancel();
		int ms = info.getLatency();
		String text = String.valueOf(ms);
		var font = Minecraft.getInstance().font;
		g.drawString(font, text, x + width - font.width(text) - 1, y, Extras.PingNumbers.color(ms));
	}
}
