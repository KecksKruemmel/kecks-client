package de.keckskruemmel.kecksclient.mixin;

import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.player.AbstractClientPlayer;
import net.minecraft.world.item.Items;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

@Mixin(AbstractClientPlayer.class)
public abstract class AbstractClientPlayerMixin {
	@Inject(method = "getFieldOfViewModifier", at = @At("HEAD"), cancellable = true)
	private void kecksclient$fixedFov(boolean firstPerson, float scale, CallbackInfoReturnable<Float> cir) {
		if (!Modules.FIXED_FOV.enabled) return;
		AbstractClientPlayer self = (AbstractClientPlayer) (Object) this;
		if (Modules.FIXED_FOV.bow.value && self.isUsingItem() && self.getUseItem().is(Items.BOW)) return;
		cir.setReturnValue(1.0f);
	}
}
