package de.keckskruemmel.kecksclient.render;

import com.mojang.blaze3d.vertex.PoseStack;
import de.keckskruemmel.kecksclient.module.Cosmetics;
import de.keckskruemmel.kecksclient.module.Modules;
import net.minecraft.client.Minecraft;
import net.minecraft.client.model.Model;
import net.minecraft.client.model.geom.ModelPart;
import net.minecraft.client.model.geom.PartPose;
import net.minecraft.client.model.geom.builders.CubeListBuilder;
import net.minecraft.client.model.geom.builders.LayerDefinition;
import net.minecraft.client.model.geom.builders.MeshDefinition;
import net.minecraft.client.model.geom.builders.PartDefinition;
import net.minecraft.client.model.player.PlayerModel;
import net.minecraft.client.renderer.SubmitNodeCollector;
import net.minecraft.client.renderer.entity.RenderLayerParent;
import net.minecraft.client.renderer.entity.layers.RenderLayer;
import net.minecraft.client.renderer.entity.state.AvatarRenderState;
import net.minecraft.client.renderer.rendertype.RenderTypes;
import net.minecraft.client.renderer.texture.OverlayTexture;
import net.minecraft.resources.Identifier;

public final class WingsLayer extends RenderLayer<AvatarRenderState, PlayerModel> {
	private static final int[] LENGTHS = {13, 17, 19, 17, 13};
	private static final String[] STYLES = {"", "federn", "fledermaus", "flamme"};
	private final WingsModel model = new WingsModel(build());

	public WingsLayer(RenderLayerParent<AvatarRenderState, PlayerModel> parent) {
		super(parent);
	}

	private static ModelPart build() {
		MeshDefinition mesh = new MeshDefinition();
		PartDefinition root = mesh.getRoot();
		for (int side = 0; side < 2; side++) {
			String name = side == 0 ? "left" : "right";
			PartDefinition wing = root.addOrReplaceChild(name, CubeListBuilder.create(), PartPose.offset(side == 0 ? 1.5f : -1.5f, 0, 0));
			for (int i = 0; i < LENGTHS.length; i++) {
				int len = LENGTHS[i];
				CubeListBuilder cube = CubeListBuilder.create().texOffs(0, i * 4);
				cube = side == 0 ? cube.addBox(0, -1.5f, 0, len, 3, 1) : cube.addBox(-len, -1.5f, 0, len, 3, 1);
				float fan = (i - 2) * 0.3f * (side == 0 ? 1 : -1);
				wing.addOrReplaceChild("f" + i, cube, PartPose.offsetAndRotation(0, 0, i * 0.06f, 0, 0, fan));
			}
		}
		return LayerDefinition.create(mesh, 64, 64).bakeRoot();
	}

	@Override
	public void submit(PoseStack pose, SubmitNodeCollector collector, int light, AvatarRenderState state, float yaw, float pitch) {
		Cosmetics c = Modules.COSMETICS;
		int style = c.wings.index;
		Minecraft mc = Minecraft.getInstance();
		if (!c.enabled || style == 0 || state.isInvisible || state.isFallFlying || mc.player == null || state.id != mc.player.getId()) return;
		float open = 0.55f + (float) Math.sin(state.ageInTicks * 0.12f * c.flap.value) * 0.28f * (c.flap.value > 0 ? 1 : 0);
		model.left.yRot = -open;
		model.right.yRot = open;
		Identifier tex = Identifier.fromNamespaceAndPath("kecksclient", "textures/wings/" + STYLES[style] + ".png");
		pose.pushPose();
		getParentModel().body.translateAndRotate(pose);
		pose.translate(0, 2 / 16f, 2.4f / 16f);
		float s = (float) c.size.value;
		pose.scale(s, s, s);
		collector.submitModel(model, state, pose, RenderTypes.entityCutoutNoCull(tex), light, OverlayTexture.NO_OVERLAY, c.wingTint(), null, state.outlineColor, null);
		pose.popPose();
	}

	private static final class WingsModel extends Model<AvatarRenderState> {
		final ModelPart left, right;

		WingsModel(ModelPart root) {
			super(root, RenderTypes::entityCutoutNoCull);
			left = root.getChild("left");
			right = root.getChild("right");
		}
	}
}
