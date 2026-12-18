package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.CloudStatus;
import net.minecraft.client.Options;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(Options.class)
public abstract class OptionsMixin {
	@Inject(method = "getCloudsType", at = @At("HEAD"), cancellable = true)
	private void kecksclient$noClouds(CallbackInfoReturnable<CloudStatus> cir) {
		if (Modules.NO_CLOUDS.enabled) cir.setReturnValue(CloudStatus.OFF);
	}
}
