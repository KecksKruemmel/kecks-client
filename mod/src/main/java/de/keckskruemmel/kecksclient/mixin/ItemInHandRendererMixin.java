package de.keckskruemmel.kecksclient.mixin;

import com.mojang.blaze3d.vertex.PoseStack;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.renderer.ItemInHandRenderer;
import net.minecraft.world.entity.HumanoidArm;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(ItemInHandRenderer.class)
public abstract class ItemInHandRendererMixin {
	@Inject(method = "applyItemArmTransform", at = @At("TAIL"))
	private void kecksclient$itemView(PoseStack pose, HumanoidArm arm, float equip, CallbackInfo ci) {
		Modules.ITEM_VIEW.apply(pose, arm);
	}
}
