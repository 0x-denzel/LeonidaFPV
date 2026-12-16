// High-resolution 3D Radiomaster Boxer controller view for Scaleform GFx 4 RADIO tab.
// Uses runtime GPU-uploaded 12-frame 3D sprite sheet (radio_boxer.rle -> 2048x1092, 512x364 per frame)
// paired with single non-nested Shape masking (GFx 4 safe), 3D-projected metallic sticks & cyan glow rings.
// Zero @:bitmap tags, zero GlowFilter on Shapes, zero nested .mask, zero drawRoundRectComplex.

import flash.Lib;
import flash.display.GradientType;
import flash.display.Graphics;
import flash.display.Loader;
import flash.display.Shape;
import flash.display.Sprite;
import flash.geom.Matrix;
import flash.net.URLRequest;

class LiftoffController extends Sprite {
	static inline var COL_WHITE = 0xFFFFFF;
	static inline var COL_CYAN = 0x38D9F5;

	static inline var CAL_SETTLE_MS = 650;
	static inline var CAM_TWEEN_MS = 750;

	var clipMask:Shape;
	var radioWrap:Sprite;
	var radioMask:Shape;
	var radioLoader:Loader;
	var sticksGfx:Shape;

	var radioImgUrl:String = "";
	var loadedRadioUrl:String = "";

	var viewW:Float = 656;
	var viewH:Float = 464;
	var curScale:Float = 1.28;
	var curOffX:Float = 0;
	var curOffY:Float = 0;

	var curPose:Int = 0;     // 0=hero,1=rotate,2=center,3=leftUp,4=leftRight,5=rightUp,6=rightRight,7=dial,8=compact
	var curFrameIdx:Int = 0; // 0..11 inside radio_boxer sheet
	var animChain:Array<Int> = [0];
	var camTweenStartMs:Int = -1;

	var targLX:Float = 0;
	var targLY:Float = 0;
	var targRX:Float = 0;
	var targRY:Float = 0;
	var curLX:Float = 0;
	var curLY:Float = 0;
	var curRX:Float = 0;
	var curRY:Float = 0;

	var camPreset:Int = -1;
	var calGlow:Int = 0;     // bit 0=left, bit 1=right, bit 2=dial
	var calStage:Int = -1;   // 0..13
	var stageStartMs:Int = 0;
	var calPilotLive:Bool = true;
	var pulsePhase:Float = 0;
	var dialNorm:Float = 0;
	var radioConn:Bool = false;

	public function new(headSemi:String, headMed:String) {
		super();
		visible = false;

		clipMask = new Shape();
		addChild(clipMask);

		// IMPORTANT (GTA VI Scaleform GFx 4): Never nest masks (sprite.mask inside parent.mask).
		// radioLoader uses ONLY radioMask (clipped in frame coords to viewport bounds);
		// sticksGfx uses ONLY clipMask.
		radioWrap = new Sprite();
		radioLoader = new Loader();
		radioWrap.addChild(radioLoader);
		radioMask = new Shape();
		radioWrap.addChild(radioMask);
		radioLoader.mask = radioMask;
		addChild(radioWrap);

		sticksGfx = new Shape();
		sticksGfx.mask = clipMask;
		addChild(sticksGfx);

		setViewport(0, 0, 656, 464);
	}

	public function setRadioImgUrl(url:String):Void {
		if (url == null) url = "";
		radioImgUrl = url;
		if (radioImgUrl != "" && radioImgUrl != loadedRadioUrl) {
			loadedRadioUrl = radioImgUrl;
			try {
				radioLoader.load(new URLRequest(radioImgUrl));
			} catch (_:Dynamic) {}
		}
	}

	public function setViewport(px:Float, py:Float, vw:Float, vh:Float) {
		x = px;
		y = py;
		viewW = vw;
		viewH = vh;
		var mg = clipMask.graphics;
		mg.clear();
		mg.beginFill(0xFFFFFF, 1.0);
		mg.drawRect(0, 0, vw, vh);
		mg.endFill();
		applyFrameTransform();
	}

	function resolveTargetPose(cam:Int, stage:Int):Int {
		if (cam == 6) return 8; // compact
		return switch (stage) {
			case 1: 1;                  // rotate
			case 2, 4, 6, 8, 10: 2;     // center
			case 3: 3;                  // leftUp
			case 5: 4;                  // leftRight
			case 7: 5;                  // rightUp
			case 9: 6;                  // rightRight
			case 12: 7;                 // dial
			default: 0;                 // hero
		};
	}

	static function buildTransitionChain(fromPose:Int, toPose:Int):Array<Int> {
		if (fromPose == toPose) return [toPose];
		inline function rev(a:Array<Int>):Array<Int> {
			var b:Array<Int> = [];
			var i = a.length - 1;
			while (i >= 0) { b.push(a[i]); i--; }
			return b;
		}
		// 12-frame chains: 9=center_leftUp_1, 10=center_rightUp_1, 11=center_dial_1
		if (fromPose == 2 && toPose == 3) return [2, 9, 3];
		if (fromPose == 3 && toPose == 2) return rev([2, 9, 3]);
		if (fromPose == 2 && toPose == 4) return [2, 9, 3, 4];
		if (fromPose == 4 && toPose == 2) return rev([2, 9, 3, 4]);
		if (fromPose == 2 && toPose == 5) return [2, 10, 5];
		if (fromPose == 5 && toPose == 2) return rev([2, 10, 5]);
		if (fromPose == 2 && toPose == 6) return [2, 10, 5, 6];
		if (fromPose == 6 && toPose == 2) return rev([2, 10, 5, 6]);
		if (fromPose == 2 && toPose == 7) return [2, 11, 7];
		if (fromPose == 7 && toPose == 2) return rev([2, 11, 7]);
		if (fromPose == 8 || toPose == 8) return [toPose];
		return [fromPose, toPose];
	}

	public function updateState(
		cam:Int, glow:Int, stage:Int, pct:Int,
		lx:Float, ly:Float, rx:Float, ry:Float,
		btns:Int, dialAngle:Float, conn:Bool,
		screenTitle:String, screenSub:String,
		pilotLive:Bool = true
	) {
		var now = Lib.getTimer();
		if (stage != calStage) {
			calStage = stage;
			stageStartMs = now;
		}
		calGlow = glow;
		calPilotLive = pilotLive;
		targLX = Math.max(-1, Math.min(1, lx));
		targLY = Math.max(-1, Math.min(1, ly));
		targRX = Math.max(-1, Math.min(1, rx));
		targRY = Math.max(-1, Math.min(1, ry));
		dialNorm = Math.max(-1, Math.min(1, (dialAngle - 25.0) / 60.0));
		radioConn = conn;
		camPreset = cam;

		var nextPose = resolveTargetPose(cam, stage);
		if (nextPose != curPose) {
			animChain = buildTransitionChain(curPose, nextPose);
			curPose = nextPose;
			if (animChain.length > 1) {
				camTweenStartMs = now;
				curFrameIdx = animChain[0];
			} else {
				camTweenStartMs = -1;
				curFrameIdx = animChain[0];
			}
		}
		stepAnim(true);
	}

	static function easeInOutCubic(t:Float):Float {
		return t < 0.5 ? 4.0 * t * t * t : 1.0 - Math.pow(-2.0 * t + 2.0, 3.0) * 0.5;
	}

	function demoEnvelope(elapsed:Int):Float {
		var t = (elapsed % 1800) / 1800.0;
		if (t < 0.28) return 0.5 - 0.5 * Math.cos((t / 0.28) * Math.PI);
		if (t < 0.68) return 1.0;
		if (t < 0.90) return 0.5 + 0.5 * Math.cos(((t - 0.68) / 0.22) * Math.PI);
		return 0.0;
	}

	public function stepAnim(forceDraw = false):Bool {
		var now = Lib.getTimer();
		pulsePhase += 0.14;
		if (pulsePhase > 6.283185) pulsePhase -= 6.283185;

		var moving = false;
		if (camTweenStartMs >= 0 && animChain.length > 1) {
			var elapsed = now - camTweenStartMs;
			if (elapsed < CAM_TWEEN_MS) {
				var k = easeInOutCubic(Math.max(0.0, elapsed / CAM_TWEEN_MS));
				var stepIdx = Math.round(k * (animChain.length - 1));
				if (stepIdx < 0) stepIdx = 0;
				if (stepIdx >= animChain.length) stepIdx = animChain.length - 1;
				curFrameIdx = animChain[stepIdx];
				moving = true;
			} else {
				curFrameIdx = animChain[animChain.length - 1];
				camTweenStartMs = -1;
			}
		}

		// Play Liftoff sample stick push/orbit animation after the 650ms camera settle beat
		// until pilot stick movement triggers takeover (!calPilotLive -> calPilotLive).
		var goalLX = targLX;
		var goalLY = targLY;
		var goalRX = targRX;
		var goalRY = targRY;
		if ((calStage == 1 || calStage == 3 || calStage == 5 || calStage == 7 || calStage == 9) && !calPilotLive) {
			var sinceStage = now - stageStartMs;
			if (sinceStage < CAL_SETTLE_MS) {
				goalLX = 0; goalLY = 0; goalRX = 0; goalRY = 0;
			} else {
				var activeMs = sinceStage - CAL_SETTLE_MS;
				if (calStage == 1) {
					var a = (activeMs / 1400.0) * Math.PI * 2.0;
					goalLX = Math.cos(a); goalLY = Math.sin(a);
					goalRX = Math.cos(-a); goalRY = Math.sin(-a);
				} else {
					var e = demoEnvelope(activeMs);
					goalLX = calStage == 5 ? e : 0.0;
					goalLY = calStage == 3 ? e : 0.0;
					goalRX = calStage == 9 ? e : 0.0;
					goalRY = calStage == 7 ? e : 0.0;
				}
			}
			moving = true;
		}

		curLX += (goalLX - curLX) * 0.42;
		curLY += (goalLY - curLY) * 0.42;
		curRX += (goalRX - curRX) * 0.42;
		curRY += (goalRY - curRY) * 0.42;

		if (Math.abs(goalLX - curLX) > 0.004 ||
			Math.abs(goalLY - curLY) > 0.004 ||
			Math.abs(goalRX - curRX) > 0.004 ||
			Math.abs(goalRY - curRY) > 0.004 ||
			calStage > 0 || calGlow > 0) {
			moving = true;
		} else {
			curLX = goalLX; curLY = goalLY; curRX = goalRX; curRY = goalRY;
		}

		if (moving || forceDraw) {
			applyFrameTransform();
			drawDynamic();
		}
		return moving;
	}

	function applyFrameTransform() {
		var fw = RadioBoxerMeta.FRAME_W;
		var fh = RadioBoxerMeta.FRAME_H;
		// Compact fits height cleanly; Calibration fills borderless viewport without exceeding viewW/viewH
		if (curPose == 8 || camPreset == 6) {
			curScale = viewH / fh;
		} else {
			curScale = Math.max(viewW / fw, viewH / fh);
		}
		var drawW = fw * curScale;
		var drawH = fh * curScale;
		curOffX = (viewW - drawW) * 0.5;
		curOffY = (viewH - drawH) * 0.5;

		// Single flat mask strictly clamped to BOTH active frame tile AND [0..viewW, 0..viewH]
		var mx0 = Math.max(0.0, -curOffX / curScale);
		var mx1 = Math.min(fw, (viewW - curOffX) / curScale);
		var my0 = Math.max(0.0, -curOffY / curScale);
		var my1 = Math.min(fh, (viewH - curOffY) / curScale);
		var rmg = radioMask.graphics;
		rmg.clear();
		if (mx1 > mx0 && my1 > my0) {
			rmg.beginFill(0xFFFFFF, 1.0);
			rmg.drawRect(mx0, my0, mx1 - mx0, my1 - my0);
			rmg.endFill();
		}

		if (loadedRadioUrl != "") {
			var cols = RadioBoxerMeta.COLS;
			radioLoader.x = -(curFrameIdx % cols) * fw;
			radioLoader.y = -Std.int(curFrameIdx / cols) * fh;
			radioWrap.scaleX = curScale;
			radioWrap.scaleY = curScale;
			radioWrap.x = curOffX;
			radioWrap.y = curOffY;
			radioWrap.visible = true;
		} else {
			radioWrap.visible = false;
		}
	}

	function gradCircle(g:Graphics, x:Float, y:Float, r:Float, c0:Int, c1:Int, a0:Float, a1:Float) {
		var m = new Matrix();
		m.createGradientBox(r * 2, r * 2, Math.PI * 0.35, x - r, y - r);
		g.beginGradientFill(GradientType.RADIAL, [c0, c1], [a0, a1], [0, 255], m);
		g.drawCircle(x, y, r);
		g.endFill();
	}

	function toScreenX(nx:Float):Float {
		return curOffX + nx * RadioBoxerMeta.FRAME_W * curScale;
	}

	function toScreenY(ny:Float):Float {
		return curOffY + ny * RadioBoxerMeta.FRAME_H * curScale;
	}

	function drawGlowRingEllipse(g:Graphics, cx:Float, cy:Float, rx:Float, ry:Float, pulse:Float) {
		g.lineStyle(Math.max(6.0, rx * 0.14), COL_CYAN, pulse * 0.28);
		g.drawEllipse(cx - rx, cy - ry, rx * 2.0, ry * 2.0);
		g.lineStyle(Math.max(3.0, rx * 0.07), COL_CYAN, Math.min(0.95, pulse * 0.88));
		g.drawEllipse(cx - rx, cy - ry, rx * 2.0, ry * 2.0);
		g.lineStyle(1.4, COL_WHITE, pulse * 0.55);
		g.drawEllipse(cx - rx, cy - ry, rx * 2.0, ry * 2.0);
		g.lineStyle();
	}

	function drawProjectedStick(
		g:Graphics,
		meta:Array<Float>,
		offset:Int,
		ringOffset:Int,
		nx:Float,
		ny:Float,
		glow:Bool,
		pulse:Float
	) {
		var sw = RadioBoxerMeta.FRAME_W * curScale;
		var sh = RadioBoxerMeta.FRAME_H * curScale;
		var bx = curOffX + meta[offset + 0] * sw;
		var by = curOffY + meta[offset + 1] * sh;
		var t0x = curOffX + meta[offset + 2] * sw;
		var t0y = curOffY + meta[offset + 3] * sh;
		var dRxX = meta[offset + 4] * sw;
		var dRxY = meta[offset + 5] * sh;
		var dRyX = meta[offset + 6] * sw;
		var dRyY = meta[offset + 7] * sh;

		var mag = Math.sqrt(nx * nx + ny * ny);
		var sx = nx; var sy = ny;
		if (mag > 1.0) { sx /= mag; sy /= mag; }

		// Positive ny = stick UP -> negate dRy
		var tx = t0x + sx * dRxX - sy * dRyX;
		var ty = t0y + sx * dRxY - sy * dRyY;

		var rRx = meta[ringOffset + 2] * sw;
		if (bx < -rRx * 2.2 || bx > viewW + rRx * 2.2) return;

		var capR = Math.max(5.5, Math.min(20.0, rRx * 0.145));

		g.lineStyle(capR * 0.65, 0x05070B, 0.36);
		g.moveTo(bx + 2, by + 4);
		g.lineTo(tx + 3, ty + 6);
		g.lineStyle();

		g.beginFill(0x2D333D, 0.96);
		g.drawCircle(bx, by, capR * 0.55);
		g.endFill();

		g.lineStyle(capR * 0.56, 0x7E8794, 1.0);
		g.moveTo(bx, by);
		g.lineTo(tx, ty);
		g.lineStyle(capR * 0.22, 0xE6ECF2, 0.92);
		g.moveTo(bx - 1, by - 1);
		g.lineTo(tx - 1, ty - 1);
		g.lineStyle();

		gradCircle(g, tx + 1, ty + 2, capR * 1.08, 0x0A0D12, 0x0A0D12, 0.45, 0.0);
		gradCircle(g, tx, ty, capR, 0xE6ECF2, 0x454D57, 1.0, 1.0);
		g.lineStyle(1.2, 0xF5F8FC, 0.72);
		g.drawCircle(tx, ty, capR);
		g.lineStyle();

		for (i in 0...10) {
			var a = (i / 10.0) * Math.PI * 2.0;
			g.beginFill(0x2A3038, 0.68);
			g.drawCircle(tx + Math.cos(a) * capR * 0.78, ty + Math.sin(a) * capR * 0.78, Math.max(0.9, capR * 0.09));
			g.endFill();
		}

		gradCircle(g, tx, ty, capR * 0.50, 0x20262E, 0x3A424D, 1.0, 1.0);
		g.beginFill(0xA4B0BE, 0.85);
		g.drawCircle(tx - capR * 0.08, ty - capR * 0.08, Math.max(1.2, capR * 0.16));
		g.endFill();

		if (glow) {
			var tr = capR * 1.38;
			g.lineStyle(Math.max(4.5, capR * 0.42), COL_CYAN, 0.34 * pulse);
			g.drawCircle(tx, ty, tr);
			g.lineStyle(Math.max(2.0, capR * 0.22), COL_CYAN, 0.92 * pulse);
			g.drawCircle(tx, ty, tr);
			g.lineStyle(1.1, COL_WHITE, 0.75 * pulse);
			g.drawCircle(tx, ty, tr);
			g.lineStyle();
		}
	}

	function drawDynamic() {
		var g = sticksGfx.graphics;
		g.clear();

		if (loadedRadioUrl == "") {
			gradCircle(g, viewW * 0.5, viewH * 0.5, viewH * 0.36, 0x283242, 0x0B0910, 0.40, 0.0);
			return;
		}

		var meta = RadioBoxerMeta.FRAMES[curFrameIdx];
		if (meta == null || meta.length < 28) return;

		var pulse = 0.62 + 0.34 * Math.sin(pulsePhase);
		var sw = RadioBoxerMeta.FRAME_W * curScale;
		var sh = RadioBoxerMeta.FRAME_H * curScale;

		if ((calGlow & 1) != 0) {
			drawGlowRingEllipse(g, toScreenX(meta[8]), toScreenY(meta[9]), meta[10] * sw, meta[11] * sh, pulse);
		}
		if ((calGlow & 2) != 0) {
			drawGlowRingEllipse(g, toScreenX(meta[20]), toScreenY(meta[21]), meta[22] * sw, meta[23] * sh, pulse);
		}

		if ((calGlow & 4) != 0) {
			var dCx = toScreenX(meta[24]);
			var dCy = toScreenY(meta[25]);
			var dRx = meta[26] * sw;
			var dRy = meta[27] * sh;
			drawGlowRingEllipse(g, dCx, dCy, dRx * 1.15, dRy * 1.15, pulse);
			var ang = -Math.PI * 0.5 - dialNorm * 1.4;
			g.beginFill(COL_CYAN, 0.95);
			g.drawCircle(dCx + Math.cos(ang) * dRx * 0.62, dCy + Math.sin(ang) * dRy * 0.62, Math.max(2.5, dRx * 0.20));
			g.endFill();
		}

		drawProjectedStick(g, meta, 0, 8, curLX, curLY, (calGlow & 1) != 0, pulse);
		drawProjectedStick(g, meta, 12, 20, curRX, curRY, (calGlow & 2) != 0, pulse);
	}
}
