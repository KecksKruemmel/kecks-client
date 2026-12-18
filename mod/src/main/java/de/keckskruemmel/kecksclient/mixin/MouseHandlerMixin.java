package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.hud.HudElements;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Minecraft;
import net.minecraft.client.MouseHandler;
import net.minecraft.client.input.MouseButtonInfo;
import net.minecraft.client.player.LocalPlayer;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.Redirect;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(MouseHandler.class)
public abstract class MouseHandlerMixin {
	@Inject(method = "onButton", at = @At("HEAD"))
	private void kecksclient$countClicks(long window, MouseButtonInfo info, int action, CallbackInfo ci) {
		if (action == 1 && Minecraft.getInstance().screen == null) HudElements.Clicks.click(info.button());
	}

	@Inject(method = "onScroll", at = @At("HEAD"), cancellable = true)
	private void kecksclient$zoomScroll(long window, double x, double y, CallbackInfo ci) {
		if (y != 0 && Modules.ZOOM.scrolled(y)) ci.cancel();
	}

	@Redirect(method = "turnPlayer", at = @At(value = "INVOKE", target = "Lnet/minecraft/client/player/LocalPlayer;turn(DD)V"))
	private void kecksclient$freelookTurn(LocalPlayer player, double dx, double dy) {
		if (Modules.FREELOOK.active()) Modules.FREELOOK.turn(dx, dy);
		else player.turn(dx, dy);
	}
}
