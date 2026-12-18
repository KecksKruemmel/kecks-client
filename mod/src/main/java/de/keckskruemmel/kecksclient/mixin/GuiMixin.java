package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.scores.Objective;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Gui.class)
public abstract class GuiMixin {
	@Inject(method = "renderVignette", at = @At("HEAD"), cancellable = true)
	private void kecksclient$noVignette(GuiGraphics g, Entity entity, CallbackInfo ci) {
		if (Modules.NO_VIGNETTE.enabled) ci.cancel();
	}

	@Inject(method = "displayScoreboardSidebar", at = @At("HEAD"), cancellable = true)
	private void kecksclient$scoreboard(GuiGraphics g, Objective objective, CallbackInfo ci) {
		if (Modules.SCOREBOARD.enabled && Modules.SCOREBOARD.hide.value) ci.cancel();
	}

	@Inject(method = "renderCrosshair", at = @At("HEAD"), cancellable = true)
	private void kecksclient$crosshair(GuiGraphics g, DeltaTracker delta, CallbackInfo ci) {
		if (!Modules.CROSSHAIR.enabled) return;
		ci.cancel();
		Modules.CROSSHAIR.draw(g, Minecraft.getInstance());
	}

	@Inject(method = "renderTextureOverlay", at = @At("HEAD"), cancellable = true)
	private void kecksclient$noPumpkin(GuiGraphics g, Identifier texture, float alpha, CallbackInfo ci) {
		if (Modules.NO_PUMPKIN.enabled && texture.getPath().contains("pumpkinblur")) ci.cancel();
	}
}
