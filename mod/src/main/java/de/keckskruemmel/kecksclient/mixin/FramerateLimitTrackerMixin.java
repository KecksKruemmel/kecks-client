package de.keckskruemmel.kecksclient.mixin;

import com.mojang.blaze3d.platform.FramerateLimitTracker;
import de.keckskruemmel.kecksclient.module.Modules;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(FramerateLimitTracker.class)
public abstract class FramerateLimitTrackerMixin {
	@Inject(method = "getFramerateLimit", at = @At("RETURN"), cancellable = true)
	private void kecksclient$background(CallbackInfoReturnable<Integer> cir) {
		cir.setReturnValue(Modules.MENU_FPS.apply(Modules.BACKGROUND_FPS.apply(cir.getReturnValue())));
	}
}
