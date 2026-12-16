// One piece of the combo HUD art, cut from the combo sheet texture (ComboSheet.hx).
// GTA VI's Scaleform rejects SWF-embedded bitmaps, so the sheet arrives as an img:// texture URL
// (hero_tex.rs url_for_combo). Same pattern as MenuPanel's hero turntable: a Loader offset to the
// piece, clipped by one un-nested mask Shape.
import flash.display.Loader;
import flash.display.Shape;
import flash.display.Sprite;
import flash.geom.ColorTransform;
import flash.net.URLRequest;

class ComboPiece extends Sprite {
	var loader:Loader;
	var clip:Shape;
	var url:String = "";

	/** The shown piece's size on the sheet (1080p pixels). */
	public var pw:Float = 0.0;
	public var ph:Float = 0.0;

	public function new() {
		super();
		loader = new Loader();
		addChild(loader);
		clip = new Shape();
		addChild(clip);
		loader.mask = clip;
		visible = false;
	}

	public function setUrl(u:String) {
		if (u == null || u == "" || u == url) return;
		url = u;
		try {
			loader.load(new URLRequest(u));
		} catch (_:Dynamic) {}
	}

	/** Shows `name` with its top-left corner at (px, py), at `scale` times its 1080p size, turned
		`rot` degrees about that corner. `cut` < 1 keeps only the left part, its edge slanted by
		`slant` sheet pixels. False (and hidden) when the piece or the texture is missing. */
	public function show(name:String, px:Float, py:Float, scale:Float, a:Float = 1.0, cut:Float = 1.0, slant:Float = 0.0, rot:Float = 0.0):Bool {
		var r = ComboSheet.rect(name);
		if (r == null || url == "") {
			visible = false;
			return false;
		}
		pw = r[2];
		ph = r[3];
		loader.x = -r[0];
		loader.y = -r[1];
		var g = clip.graphics;
		g.clear();
		g.beginFill(0xFFFFFF, 1.0);
		if (cut >= 1.0) {
			g.drawRect(0, 0, pw, ph);
		} else {
			var cw = Math.max(0.0, pw * cut);
			g.moveTo(0, 0);
			g.lineTo(cw + slant * 0.5, 0);
			g.lineTo(cw - slant * 0.5, ph);
			g.lineTo(0, ph);
			g.lineTo(0, 0);
		}
		g.endFill();
		x = px;
		y = py;
		scaleX = scale;
		scaleY = scale;
		rotation = rot;
		alpha = a;
		visible = true;
		return true;
	}

	/** Multiplies the piece's colour (1, 1, 1 leaves it as drawn). */
	public function tint(r:Float, g:Float, b:Float) {
		transform.colorTransform = new ColorTransform(r, g, b, 1.0, 0, 0, 0, 0);
	}
}
