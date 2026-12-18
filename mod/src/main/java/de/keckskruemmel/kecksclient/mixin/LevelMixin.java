package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.world.level.Level;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(Level.class)
public abstract class LevelMixin {
	@Inject(method = "getRainLevel", at = @At("HEAD"), cancellable = true)
	private void kecksclient$rain(float partial, CallbackInfoReturnable<Float> cir) {
		if (Modules.NO_RAIN.enabled && ((Level) (Object) this).isClientSide()) cir.setReturnValue(Modules.NO_RAIN.rain());
	}

	@Inject(method = "getThunderLevel", at = @At("HEAD"), cancellable = true)
	private void kecksclient$thunder(float partial, CallbackInfoReturnable<Float> cir) {
		if (Modules.NO_RAIN.enabled && ((Level) (Object) this).isClientSide()) cir.setReturnValue(Modules.NO_RAIN.thunder());
	}
}
