package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Minecraft;
import net.minecraft.client.OptionInstance;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(OptionInstance.class)
public abstract class OptionInstanceMixin {
	@Inject(method = "get", at = @At("HEAD"), cancellable = true)
	private void kecksclient$override(CallbackInfoReturnable<Object> cir) {
		if (Modules.savingOptions || !Modules.FULLBRIGHT.enabled && !Modules.NO_SHADOWS.enabled) return;
		Minecraft mc = Minecraft.getInstance();
		if (mc == null || mc.options == null) return;
		if (Modules.FULLBRIGHT.enabled && (Object) this == mc.options.gamma()) cir.setReturnValue(16.0);
		else if (Modules.NO_SHADOWS.enabled && (Object) this == mc.options.entityShadows()) cir.setReturnValue(false);
	}
}
