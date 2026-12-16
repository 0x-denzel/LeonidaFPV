// LeonidaFPV cyberpunk menu — 1:1 Scaleform AS3 port of design/menu-prototype/index.html
// Uses exact Saira Condensed (500/600/700) + Saira (500/600) fonts and 1:1 CSS tokens/padding/spacing.

import flash.display.GradientType;
import flash.display.Graphics;
import flash.display.Loader;
import flash.display.Shape;
import flash.display.Sprite;
import flash.filters.BitmapFilter;
import flash.filters.GlowFilter;
import flash.geom.Matrix;
import flash.geom.Rectangle;
import flash.net.URLRequest;
import flash.text.Font;
import flash.text.TextField;
import flash.text.TextFormat;
import flash.text.TextFormatAlign;

@:font("SairaCondensed-Medium.ttf", " -~°×·À-ÿ")
class SairaCond500Font extends Font {}

@:font("SairaCondensed-SemiBold.ttf", " -~°×·À-ÿ")
class SairaCond600Font extends Font {}

@:font("SairaCondensed-Bold.ttf", " -~°×·À-ÿ")
class SairaCond700Font extends Font {}

@:font("Saira-Medium.ttf", " -~°×·À-ÿ")
class Saira500Font extends Font {}

@:font("Saira-SemiBold.ttf", " -~°×·À-ÿ")
class Saira600Font extends Font {}

class MenuPanel extends Sprite {
	static inline var COL_PINK = 0xFF3D8B;
	static inline var COL_ORANGE = 0xFF8A3D;
	static inline var COL_TEAL = 0x4FD1C5;
	static inline var COL_GLASS = 0x1C161E; // --glass: rgba(28, 22, 30, 0.58)
	static inline var COL_ROW = 0x141016;   // --row: rgba(20, 16, 22, 0.55)
	static inline var COL_WHITE = 0xFFFFFF;
	static inline var COL_GREEN = 0x3DDC84;
	static inline var COL_RED = 0xFF5A5A;
	static inline var COL_CYAN = 0x38D9F5;
	static inline var COL_AMBER = 0xFFB020;

	static var TABS = ["FLY", "DRONE", "OSD", "CAMERA", "RADIO"];
	static var TAB_WIDTHS = [124.0, 154.0, 124.0, 174.0, 154.0];
	static var RAD_SUBS = ["CALIBRATE", "RATES", "CONTROL", "ADVANCED"];
	static var LANG_NAMES = ["English", "Español", "Português (BR)", "Français", "Deutsch", "Chinese (ZH)", "Japanese (JA)"];
	static var LANG_TABS:Array<Array<String>> = [
		["FLY", "DRONE", "OSD", "CAMERA", "RADIO"],
		["VOLAR", "DRON", "OSD", "CÁMARA", "RADIO"],
		["VOAR", "DRONE", "OSD", "CÂMERA", "RÁDIO"],
		["VOLER", "DRONE", "OSD", "CAMÉRA", "RADIO"],
		["FLUG", "DROHNE", "OSD", "KAMERA", "FUNK"],
		["FLY", "DRONE", "OSD", "CAMERA", "RADIO"],
		["FLY", "DRONE", "OSD", "CAMERA", "RADIO"],
	];
	static var LANG_ABOUT = ["ABOUT", "ACERCA", "SOBRE", "À PROPOS", "INFO", "ABOUT", "ABOUT"];
	static var LANG_SUB = [
		"FPV DRONE MOD FOR GRAND THEFT AUTO VI",
		"MOD DE DRON FPV PARA GRAND THEFT AUTO VI",
		"MOD DE DRONE FPV PARA GRAND THEFT AUTO VI",
		"MOD DRONE FPV POUR GRAND THEFT AUTO VI",
		"FPV-DROHNEN-MOD FÜR GRAND THEFT AUTO VI",
		"FPV DRONE MOD FOR GRAND THEFT AUTO VI",
		"FPV DRONE MOD FOR GRAND THEFT AUTO VI",
	];
	static var LANG_TIP_TITLE = [
		"SUPPORT DEVELOPMENT",
		"APOYAR EL DESARROLLO",
		"APOIAR O DESENVOLVIMENTO",
		"SOUTENIR LE DÉVELOPPEMENT",
		"ENTWICKLUNG UNTERSTÜTZEN",
		"SUPPORT DEVELOPMENT",
		"SUPPORT DEVELOPMENT",
	];
	static var LANG_TIP_BODY = [
		"Tips help fund ongoing flight physics tuning, new airframe models, radio hardware profiles, and testing across game updates.",
		"Las propinas ayudan a financiar el ajuste físico de vuelo, nuevos modelos de drones, emisoras y pruebas en cada actualización.",
		"As gorjetas ajudam a financiar o ajuste da física de voo, novos modelos de drones, perfis de rádio e testes entre atualizações.",
		"Vos contributions soutiennent le réglage physique du vol, les nouveaux châssis, le support des radios et les tests.",
		"Trinkgelder unterstützen Flugphysik-Feintuning, neue Drohnenmodelle, Funk-Unterstützung und Tests bei Updates.",
		"Tips help fund ongoing flight physics tuning, new airframe models, radio hardware profiles, and testing across game updates.",
		"Tips help fund ongoing flight physics tuning, new airframe models, radio hardware profiles, and testing across game updates.",
	];

	var fHeadMed:String;  // Saira Condensed 500
	var fHeadSemi:String; // Saira Condensed 600
	var fHeadBold:String; // Saira Condensed 700
	var fBody:String;     // Saira 500
	var fOsd:String;      // Saira 600
	var fMono:String;     // DejaVuSans-Bold fallback (analog / betaflight)

	var veil:Shape;
	var stageRoot:Sprite;
	var chrome:Shape;
	var rowsGfx:Shape;
	var rightGfx:Shape;

	// Pooled TextFields
	var tfBrand:TextField;
	var tfBadge:TextField;
	var tfSubBadge:TextField;
	var tfAboutBtn:TextField;
	var tfTabs:Array<TextField> = [];
	var tfCaption:TextField;
	var tfFootLeft:TextField;
	var tfHints:Array<TextField> = [];
	var tfHintGlyphs:Array<TextField> = [];
	var tfHintGlyphs2:Array<TextField> = [];

	static inline var MAX_VIS_ROWS = 10;
	var tfRowLabels:Array<TextField> = [];
	var tfRowVals:Array<TextField> = [];
	var tfSegChips:Array<Array<TextField>> = [];

	// Calibration mode card & about UI TextFields
	var tfCalBadge:TextField;
	var tfCalStep:TextField;
	var tfCalTitle:TextField;
	var tfCalSub:TextField;
	var tfCalCd:TextField;
	var tfCalStatL:TextField;
	var tfCalStatR:TextField;
	var tfUbarLbl:Array<TextField> = [];
	var tfCalBtns:Array<TextField> = [];
	var tfCalWarnBtns:Array<TextField> = [];
	var tfCalDialLbl:TextField;
	var tfCalDialSeg:Array<TextField> = [];
	var tfCalSumLbl:Array<TextField> = [];
	var tfCalSumVal:Array<TextField> = [];
	var tfAboutTitle:TextField;
	var tfAboutBody:TextField;
	var tfAboutBtns:Array<TextField> = [];
	var tfAboutMetaLbl:Array<TextField> = [];
	var tfAboutMetaVal:Array<TextField> = [];

	var tfRightTitle:TextField;
	var tfRightSub:TextField;
	var tfRightNote:TextField;
	var tfStatSmall:Array<TextField> = [];
	var tfStatBig:Array<TextField> = [];
	var tfSumLeft:Array<TextField> = [];
	var tfSumRight:Array<TextField> = [];
	var tfRadioBarsLbl:Array<TextField> = [];
	var tfRadioBarsVal:Array<TextField> = [];
	var tfGimbalLbl:Array<TextField> = [];
	var tfRcBtns:Array<TextField> = [];
	var tfPreview:Array<TextField> = [];
	var tfCamAngle:TextField;
	var tfCamFov:TextField;
	var tfCurveMax:TextField;
	var ctrlView:LiftoffController;
	var tfRadSubPills:Array<TextField> = [];
	var tfRadAlert:TextField;
	var tfRadAux:Array<TextField> = [];
	var tfRadRaw:Array<TextField> = [];
	var tfRadMeta:Array<TextField> = [];

	// Parsed Tab 5 (RADIO) payload state
	var radSub:Int = 0;
	var radCalStage:Int = 0;
	var radCalStep:Int = 0;
	var radCalPct:Int = 0;
	var radCalAlert:Bool = false;
	var radCalTitle:String = "";
	var radCalHint:String = "";
	var radCalCam:Int = 0;
	var radCalGlow:Int = 0;
	var radStickMode:Int = 2;
	var radRawCnt:Int = 0;
	var radBtnCnt:Int = 0;
	var radRawAxes:Array<Float> = [for (_ in 0...8) 0.0];
	var radMinAxes:Array<Float> = [for (_ in 0...8) -1.0];
	var radMaxAxes:Array<Float> = [for (_ in 0...8) 1.0];
	var radCenterAxes:Array<Float> = [for (_ in 0...8) 0.0];
	var radStickAxes:Array<Int> = [-1, -1, -1, -1];
	var radRatesValid:Bool = false;
	var radRatesType:Int = 3;
	var radRateAxis:Int = 0;
	var radRcRate:Array<Float> = [7.0, 7.0, 7.0];
	var radSrate:Array<Float> = [67.0, 67.0, 67.0];
	var radExpo:Array<Float> = [0.0, 0.0, 0.0];
	var radMaxDps:Array<Float> = [670.0, 670.0, 670.0];
	var radThrMid:Float = 50.0;
	var radThrExpo:Float = 0.0;
	var radAuxLive:Array<Float> = [for (_ in 0...6) -1.0];
	var radAuxBind:Array<String> = ["-", "-", "-", "-", "-", "-"];
	var radAuxTgl:Array<Int> = [0, 0, 0, 0, 0, 0];
	var radDzPct:Int = 4;
	var radGimbalInfo:Array<Int> = [-1, 0, 0, 5, 25];
	var radStatusMsg:String = "";
	var radCalSecs:Int = 5;
	var radCalPilotLive:Bool = true;
	var radCalDone:Bool = false;
	var radCalLiveStatus:String = "";
	var radUbarVal:Array<Float> = [0.0, 0.0, 0.0, 0.0];
	var radUbarMin:Array<Float> = [-1.0, -1.0, -1.0, -1.0];
	var radUbarMax:Array<Float> = [1.0, 1.0, 1.0, 1.0];
	var radUbarActIdx:Int = -1;

	var stageW:Float = 1920;
	var stageH:Float = 1080;

	// Parsed payload state
	var aboutOpen:Bool = false;
	var langIdx:Int = 0;
	var osdLadder:Bool = true;
	var stickOverlay:Bool = true;
	var crosshairOn:Bool = true;
	var osdRadarMode:Int = 0; // 0=Compass, 1=Minimap, 2=Both, 3=Off
	var osdMarker:Bool = true;
	var osdTricks:Bool = true;
	var tabIdx:Int = 0;
	var inputDev:String = "kb";
	var droneTitle:String = "Freestyler 5\"";
	var flightState:String = "Ready to fly";
	var modeLabel:String = "Acro";
	var osdLabel:String = "DJI Avata 2";
	var camSummary:String = "25° · FOV Preset";
	var videoSummary:String = "Analog 4:3";
	var radioName:String = "No radio";
	var radioConn:Bool = false;
	var rateCenter:Float = 70;
	var rateMax:Float = 670;
	var rateExpo:Float = 0;
	var thrExpo:Float = 0;
	var uptilt:Float = 25;
	var fov:Float = 100;
	var isWide:Bool = false;
	var osdMode:Int = 0;
	var rcRoll:Float = 0;
	var rcPitch:Float = 0;
	var rcThr:Float = -1;
	var rcYaw:Float = 0;
	var rcBtns:Int = 0;
	var isRc3:Bool = false;
	var heroKind:String = "five";
	var droneStats:Array<Array<String>> = [];

	var rowData:Array<Array<String>> = [];
	var selRow:Int = 0;
	var scrollTop:Int = 0;
	var captionText:String = "";

	// Smooth 60 FPS local motion state (interpolated inside tickAnim without IPC overhead)
	var openAnim:Float = 1.0;
	var prevTabIdx:Int = -1;
	var animTabX:Float = 0;
	var animTabW:Float = 120;
	var animFocusY:Float = -1;
	var animTogs:Array<Float> = [for (_ in 0...MAX_VIS_ROWS) 0.0];
	var animSlds:Array<Float> = [for (_ in 0...MAX_VIS_ROWS) 0.0];
	var togInit:Array<Bool> = [for (_ in 0...MAX_VIS_ROWS) false];
	var sldInit:Array<Bool> = [for (_ in 0...MAX_VIS_ROWS) false];
	var animRoll:Float = 0;
	var animPitch:Float = 0;
	var animThr:Float = -1;
	var animYaw:Float = 0;
	var animTilt:Float = 25;
	var animFov:Float = 100;
	var heroPhase:Float = 0;
	var dirtyAnim:Bool = false;

	// GTA VI GPU-uploaded 24-frame 3D turntable sheet (1200x560 = 6x4 @ 200x140 via img://)
	var heroWrap:Sprite;
	var heroMask:Shape;
	var heroLoader:Loader;
	var heroImgUrl:String = "";
	var loadedHeroUrl:String = "";
	var radioImgUrl:String = "";
	public var dbgPhase:String = "";
	public var lastErr:String = "";

	static function safeStr(v:String):String {
		return v == null ? "" : v;
	}

	static function up(v:String):String {
		return v == null ? "" : v.toUpperCase();
	}

	static function safeInt(v:String, def:Int):Int {
		if (v == null || v == "") return def;
		var n = Std.parseInt(v);
		return n == null ? def : n;
	}

	static function safeFloat(v:String, def:Float):Float {
		if (v == null || v == "") return def;
		var n = Std.parseFloat(v);
		return Math.isNaN(n) ? def : n;
	}

	static function errDetail(e:Dynamic):String {
		var msg = "";
		try { msg = Std.string(Reflect.field(e, "message")); } catch (_:Dynamic) {}
		var id = "";
		try { id = Std.string(Reflect.field(e, "errorID")); } catch (_:Dynamic) {}
		return Std.string(e) + (id != "" && id != "null" ? " #" + id : "") + (msg != "" && msg != "null" ? " (" + msg + ")" : "");
	}

	public function onOpen() {
		openAnim = 0.0;
		alpha = 0.0;
		animFocusY = -1;
		for (i in 0...MAX_VIS_ROWS) { togInit[i] = false; sldInit[i] = false; }
		dirtyAnim = true;
	}

	public function tickAnim() {
		if (!visible) return;
		if (tabIdx == 1) {
			heroPhase += 0.13;
			if (heroPhase >= 24.0) heroPhase -= 24.0;
			dirtyAnim = true;
		}
		if (!aboutOpen && tabIdx == 4 && (radSub == 0 || radSub == 2) && ctrlView.visible) {
			if (ctrlView.stepAnim(false)) dirtyAnim = true;
		}
		if (!dirtyAnim) return;
		try {
			redraw();
		} catch (e:Dynamic) {
			lastErr = "anim[" + dbgPhase + "]: " + errDetail(e);
			dirtyAnim = false;
		}
	}

	public function new(_unusedHead:String, _unusedBody:String, monoFont:String) {
		super();
		visible = false;

		Font.registerFont(SairaCond500Font);
		Font.registerFont(SairaCond600Font);
		Font.registerFont(SairaCond700Font);
		Font.registerFont(Saira500Font);
		Font.registerFont(Saira600Font);
		fHeadMed = new SairaCond500Font().fontName;
		fHeadSemi = new SairaCond600Font().fontName;
		fHeadBold = new SairaCond700Font().fontName;
		fBody = new Saira500Font().fontName;
		fOsd = new Saira600Font().fontName;
		fMono = monoFont;

		veil = new Shape();
		addChild(veil);

		stageRoot = new Sprite();
		addChild(stageRoot);

		chrome = new Shape();
		stageRoot.addChild(chrome);
		rowsGfx = new Shape();
		stageRoot.addChild(rowsGfx);
		rightGfx = new Shape();
		stageRoot.addChild(rightGfx);

		ctrlView = new LiftoffController(fHeadSemi, fHeadMed);
		stageRoot.addChild(ctrlView);

		heroWrap = new Sprite();
		heroLoader = new Loader();
		heroWrap.addChild(heroLoader);
		heroMask = new Shape();
		heroMask.graphics.beginFill(0xFFFFFF, 1.0);
		heroMask.graphics.drawRect(0, 0, 200, 140);
		heroMask.graphics.endFill();
		heroWrap.addChild(heroMask);
		heroLoader.mask = heroMask;
		heroWrap.visible = false;
		stageRoot.addChild(heroWrap);

		tfBrand = mkTf(stageRoot, fHeadBold, 74, COL_WHITE, TextFormatAlign.LEFT);
		tfBrand.text = "LEONIDAFPV";
		tfBadge = mkTf(stageRoot, fHeadSemi, 20, COL_WHITE, TextFormatAlign.CENTER);
		tfBadge.text = "DRONE MOD V0.1";
		tfSubBadge = mkTf(stageRoot, fHeadSemi, 20, COL_WHITE, TextFormatAlign.LEFT, 0.85);
		tfSubBadge.text = "FPV SETTINGS";
		tfAboutBtn = mkTf(stageRoot, fHeadSemi, 22, COL_WHITE, TextFormatAlign.CENTER);
		tfAboutBtn.text = "ABOUT";

		for (t in TABS) {
			var tf = mkTf(stageRoot, fHeadSemi, 34, COL_WHITE, TextFormatAlign.CENTER, 0.88);
			tf.text = t;
			tfTabs.push(tf);
		}

		for (i in 0...MAX_VIS_ROWS) {
			tfRowLabels.push(mkTf(stageRoot, fHeadSemi, 32, COL_WHITE, TextFormatAlign.LEFT));
			tfRowVals.push(mkTf(stageRoot, fHeadSemi, 26, COL_WHITE, TextFormatAlign.RIGHT, 0.62));
			var chips:Array<TextField> = [];
			for (c in 0...5) {
				chips.push(mkTf(stageRoot, fHeadSemi, 22, COL_WHITE, TextFormatAlign.CENTER));
			}
			tfSegChips.push(chips);
		}

		tfCaption = mkTf(stageRoot, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.62);
		tfCaption.wordWrap = true;
		tfCaption.multiline = true;

		tfFootLeft = mkTf(stageRoot, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.75);
		tfFootLeft.text = "LEONIDAFPV // V0.1";

		for (i in 0...4) {
			tfHintGlyphs.push(mkTf(stageRoot, fHeadSemi, 20, COL_WHITE, TextFormatAlign.CENTER));
			tfHintGlyphs2.push(mkTf(stageRoot, fHeadSemi, 20, COL_WHITE, TextFormatAlign.CENTER));
			tfHints.push(mkTf(stageRoot, fHeadSemi, 26, COL_WHITE, TextFormatAlign.LEFT));
		}

		tfRightTitle = mkTf(stageRoot, fHeadBold, 44, COL_WHITE, TextFormatAlign.LEFT);
		tfRightSub = mkTf(stageRoot, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.62);
		tfRightNote = mkTf(stageRoot, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.62);

		for (i in 0...6) {
			tfStatSmall.push(mkTf(stageRoot, fHeadMed, 20, COL_WHITE, TextFormatAlign.LEFT, 0.62));
			tfStatBig.push(mkTf(stageRoot, fHeadSemi, 34, COL_WHITE, TextFormatAlign.LEFT));
		}
		for (i in 0...5) {
			tfSumLeft.push(mkTf(stageRoot, fHeadMed, 24, COL_WHITE, TextFormatAlign.LEFT, 0.62));
			tfSumRight.push(mkTf(stageRoot, fHeadSemi, 28, COL_WHITE, TextFormatAlign.RIGHT));
		}
		for (i in 0...4) {
			tfRadioBarsLbl.push(mkTf(stageRoot, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.62));
			tfRadioBarsVal.push(mkTf(stageRoot, fHeadSemi, 24, COL_WHITE, TextFormatAlign.RIGHT));
		}
		tfGimbalLbl.push(mkTf(stageRoot, fHeadMed, 20, COL_WHITE, TextFormatAlign.CENTER, 0.62));
		tfGimbalLbl.push(mkTf(stageRoot, fHeadMed, 20, COL_WHITE, TextFormatAlign.CENTER, 0.62));
		for (i in 0...8) {
			tfRcBtns.push(mkTf(stageRoot, fHeadSemi, 18, COL_WHITE, TextFormatAlign.CENTER));
		}
		var osdShadow:Array<BitmapFilter> = [new GlowFilter(0x000000, 0.90, 2.5, 2.5, 3.0, 1)];
		for (i in 0...22) {
			var ptf = mkTf(stageRoot, fOsd, 22, COL_WHITE, TextFormatAlign.LEFT);
			ptf.filters = osdShadow;
			tfPreview.push(ptf);
		}
		tfCamAngle = mkTf(stageRoot, fHeadSemi, 38, COL_WHITE, TextFormatAlign.LEFT);
		tfCamFov = mkTf(stageRoot, fHeadMed, 32, COL_WHITE, TextFormatAlign.LEFT, 0.65);
		tfCurveMax = mkTf(stageRoot, fHeadSemi, 24, COL_WHITE, TextFormatAlign.LEFT);
		for (i in 0...4) tfRadSubPills.push(mkTf(stageRoot, fHeadSemi, 20, COL_WHITE, TextFormatAlign.CENTER));
		tfRadAlert = mkTf(stageRoot, fHeadSemi, 18, 0xFFF3D6, TextFormatAlign.CENTER);
		for (i in 0...6) tfRadAux.push(mkTf(stageRoot, fHeadSemi, 18, COL_WHITE, TextFormatAlign.LEFT));
		for (i in 0...8) tfRadRaw.push(mkTf(stageRoot, fHeadMed, 18, COL_WHITE, TextFormatAlign.LEFT));
		for (i in 0...8) tfRadMeta.push(mkTf(stageRoot, fHeadSemi, 20, COL_WHITE, TextFormatAlign.LEFT));

		tfCalBadge = mkTf(stageRoot, fHeadBold, 17, COL_WHITE, TextFormatAlign.CENTER);
		tfCalStep = mkTf(stageRoot, fHeadSemi, 22, COL_CYAN, TextFormatAlign.RIGHT);
		tfCalTitle = mkTf(stageRoot, fHeadBold, 30, COL_WHITE, TextFormatAlign.LEFT);
		tfCalSub = mkTf(stageRoot, fHeadMed, 19, COL_WHITE, TextFormatAlign.LEFT, 0.72);
		tfCalCd = mkTf(stageRoot, fHeadBold, 22, COL_CYAN, TextFormatAlign.CENTER);
		tfCalStatL = mkTf(stageRoot, fHeadSemi, 18, COL_CYAN, TextFormatAlign.LEFT);
		tfCalStatR = mkTf(stageRoot, fHeadSemi, 18, COL_WHITE, TextFormatAlign.RIGHT, 0.65);
		for (i in 0...4) tfUbarLbl.push(mkTf(stageRoot, fHeadMed, 17, COL_WHITE, TextFormatAlign.LEFT, 0.78));
		for (i in 0...4) tfCalBtns.push(mkTf(stageRoot, fHeadSemi, 21, COL_WHITE, TextFormatAlign.CENTER));
		for (i in 0...2) tfCalWarnBtns.push(mkTf(stageRoot, fHeadSemi, 17, COL_WHITE, TextFormatAlign.CENTER));
		tfCalDialLbl = mkTf(stageRoot, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.85);
		tfCalDialLbl.text = "DIAL HARDWARE";
		for (i in 0...2) tfCalDialSeg.push(mkTf(stageRoot, fHeadSemi, 19, COL_WHITE, TextFormatAlign.CENTER));
		for (i in 0...6) {
			tfCalSumLbl.push(mkTf(stageRoot, fHeadMed, 16, COL_WHITE, TextFormatAlign.LEFT, 0.62));
			tfCalSumVal.push(mkTf(stageRoot, fHeadSemi, 22, COL_WHITE, TextFormatAlign.LEFT));
		}
		tfAboutTitle = mkTf(stageRoot, fHeadBold, 26, COL_WHITE, TextFormatAlign.LEFT);
		tfAboutBody = mkTf(stageRoot, fBody, 17, COL_WHITE, TextFormatAlign.LEFT, 0.85);
		tfAboutBody.wordWrap = true;
		tfAboutBody.multiline = true;
		for (i in 0...2) tfAboutBtns.push(mkTf(stageRoot, fHeadSemi, 18, COL_WHITE, TextFormatAlign.CENTER));
		for (i in 0...3) {
			tfAboutMetaLbl.push(mkTf(stageRoot, fHeadMed, 16, COL_WHITE, TextFormatAlign.LEFT, 0.62));
			tfAboutMetaVal.push(mkTf(stageRoot, fHeadSemi, 22, COL_WHITE, TextFormatAlign.LEFT));
		}
	}

	function mkTf(parent:Sprite, fontName:String, size:Int, col:Int, align:TextFormatAlign, alpha = 1.0):TextField {
		var tf = new TextField();
		tf.embedFonts = true;
		tf.selectable = false;
		tf.alpha = alpha;
		tf.defaultTextFormat = new TextFormat(fontName, size, col, false, null, null, null, null, align);
		parent.addChild(tf);
		return tf;
	}

	function fmt(tf:TextField, fontName:String, size:Int, col:Int, align:TextFormatAlign, alpha = 1.0) {
		var keep = tf.text;
		tf.alpha = alpha;
		tf.defaultTextFormat = new TextFormat(fontName, size, col, false, null, null, null, null, align);
		tf.text = keep;
	}

	// Centers a TextField cleanly inside [boxY, boxY + boxH] and sizes height with generous descender margin.
	function centerTf(tf:TextField, boxY:Float, boxH:Float) {
		var th = tf.textHeight;
		tf.height = th + 10;
		tf.y = boxY + (boxH - th) * 0.5 - 2.0;
	}

	function fitText(tf:TextField, fontName:String, maxSize:Int, minSize:Int, col:Int, align:TextFormatAlign, alpha = 1.0) {
		var sz = maxSize;
		while (sz >= minSize) {
			fmt(tf, fontName, sz, col, align, alpha);
			if (tf.textWidth <= tf.width - 4 || sz == minSize) break;
			sz -= 2;
		}
	}

	public function setStageSize(w:Float, h:Float) {
		stageW = w;
		stageH = h;
		if (visible) redraw();
	}

	public function setData(payload:String, selected:Int, caption:String) {
		dbgPhase = "parse:init";
		lastErr = "";
		captionText = safeStr(caption);
		selRow = selected;
		rowData = [];
		var pStr = safeStr(payload);
		var lines = pStr.split("\n");
		if (lines.length > 0 && lines[0].substr(0, 4) == "HDR\t") {
			dbgPhase = "parse:hdr";
			var h = lines[0].split("\t");
			tabIdx = h.length > 1 ? safeInt(h[1], 0) : 0;
			inputDev = h.length > 2 ? safeStr(h[2]) : "kb";
			if (inputDev == "") inputDev = "kb";
			droneTitle = h.length > 3 ? safeStr(h[3]) : "";
			flightState = h.length > 4 ? safeStr(h[4]) : "";
			modeLabel = h.length > 5 ? safeStr(h[5]) : "Acro";
			osdLabel = h.length > 6 ? safeStr(h[6]) : "";
			camSummary = h.length > 7 ? safeStr(h[7]) : "";
			videoSummary = h.length > 8 ? safeStr(h[8]) : "";
			radioName = h.length > 9 ? safeStr(h[9]) : "No radio";
			radioConn = h.length > 10 && h[10] == "1";
			rateCenter = h.length > 11 ? safeFloat(h[11], 70) : 70;
			rateMax = h.length > 12 ? safeFloat(h[12], 670) : 670;
			rateExpo = h.length > 13 ? safeFloat(h[13], 0) : 0;
			thrExpo = h.length > 14 ? safeFloat(h[14], 0) : 0;
			uptilt = h.length > 15 ? safeFloat(h[15], 25) : 25;
			fov = h.length > 16 ? safeFloat(h[16], 100) : 100;
			isWide = h.length > 17 && h[17] == "1";
			osdMode = h.length > 18 ? safeInt(h[18], 0) : 0;
			rcRoll = h.length > 19 ? safeFloat(h[19], 0) : 0;
			rcPitch = h.length > 20 ? safeFloat(h[20], 0) : 0;
			rcThr = h.length > 21 ? safeFloat(h[21], -1) : -1;
			rcYaw = h.length > 22 ? safeFloat(h[22], 0) : 0;
			rcBtns = h.length > 23 ? safeInt(h[23], 0) : 0;
			isRc3 = h.length > 24 && h[24] == "1";
			var st = (h.length > 25 ? safeStr(h[25]) : "").split("|");
			heroKind = st.length > 0 && st[0] != "" ? safeStr(st[0]) : "five";
			droneStats = [
				["WEIGHT", st.length > 1 ? safeStr(st[1]) : "—"],
				["BATTERY", st.length > 2 ? safeStr(st[2]) : "—"],
				["MOTOR", st.length > 3 ? safeStr(st[3]) : "—"],
				["PROPS", st.length > 4 ? safeStr(st[4]) : "—"],
				["CAMERA", st.length > 5 ? safeStr(st[5]) : "—"],
				["VIDEO", st.length > 6 ? safeStr(st[6]) : "—"],
			];
			heroImgUrl = h.length > 26 ? safeStr(h[26]) : "";
			aboutOpen = h.length > 27 && h[27] == "1";
			langIdx = h.length > 28 ? safeInt(h[28], 0) : 0;
			if (langIdx < 0 || langIdx >= LANG_TABS.length) langIdx = 0;
			osdLadder = h.length <= 29 || h[29] == "1";
			stickOverlay = h.length <= 30 || h[30] == "1";
			radioImgUrl = h.length > 31 ? safeStr(h[31]) : "";
			crosshairOn = h.length <= 32 || h[32] == "1";
			osdRadarMode = h.length > 33 ? safeInt(h[33], 0) : 0;
			if (osdRadarMode < 0 || osdRadarMode > 3) osdRadarMode = 0;
			osdMarker = h.length <= 34 || h[34] == "1";
			osdTricks = h.length <= 35 || h[35] == "1";
			ctrlView.setRadioImgUrl(radioImgUrl);
			dbgPhase = "parse:rows";
			for (i in 1...lines.length) {
				var p = lines[i].split("\t");
				if (p.length >= 3 && p[0] == "ROW") {
					rowData.push([safeStr(p[1]), safeStr(p[2]), p.length > 3 ? safeStr(p[3]) : ""]);
				} else if (p.length >= 25 && p[0] == "RAD") {
					radSub = safeInt(p[1], 0);
					radCalStage = safeInt(p[2], 0);
					radCalStep = safeInt(p[3], 0);
					radCalPct = safeInt(p[4], 0);
					radCalAlert = p[5] == "1";
					radCalTitle = safeStr(p[6]);
					radCalHint = safeStr(p[7]);
					radCalCam = safeInt(p[8], 0);
					radCalGlow = safeInt(p[9], 0);
					radStickMode = safeInt(p[10], 2);
					radRawCnt = safeInt(p[11], 0);
					parseFloatCsv(p[12], radRawAxes, 0.0);
					parseFloatCsv(p[13], radMinAxes, -1.0);
					parseFloatCsv(p[14], radMaxAxes, 1.0);
					parseFloatCsv(p[15], radCenterAxes, 0.0);
					parseIntCsv(p[16], radStickAxes, -1);
					radRatesValid = p[17] == "1";
					radRatesType = safeInt(p[18], 3);
					radRateAxis = safeInt(p[19], 0);
					parseFloatCsv(p[20], radRcRate, 7.0);
					parseFloatCsv(p[21], radSrate, 67.0);
					parseFloatCsv(p[22], radExpo, 0.0);
					parseFloatCsv(p[23], radMaxDps, 670.0);
					radThrMid = safeFloat(p[24], 50.0);
					radThrExpo = safeFloat(p[25], 0.0);
					if (p.length > 26) parseFloatCsv(p[26], radAuxLive, -1.0);
					if (p.length > 27) {
						var bks = safeStr(p[27]).split(",");
						for (k in 0...6) radAuxBind[k] = k < bks.length ? safeStr(bks[k]) : "-";
					}
					if (p.length > 28) radDzPct = safeInt(p[28], 4);
					if (p.length > 29) parseIntCsv(p[29], radGimbalInfo, 0);
					radStatusMsg = p.length > 30 ? safeStr(p[30]) : "";
					if (p.length > 31) parseIntCsv(p[31], radAuxTgl, 0);
					if (p.length > 32) radBtnCnt = safeInt(p[32], 0);
					radCalSecs = p.length > 33 ? safeInt(p[33], 5) : 5;
					radCalPilotLive = p.length <= 34 || p[34] == "1";
					radCalDone = p.length > 35 && p[35] == "1";
					radCalLiveStatus = p.length > 36 ? safeStr(p[36]) : "";
					if (p.length > 37) parseFloatCsv(p[37], radUbarVal, 0.0);
					if (p.length > 38) parseFloatCsv(p[38], radUbarMin, -1.0);
					if (p.length > 39) parseFloatCsv(p[39], radUbarMax, 1.0);
					radUbarActIdx = p.length > 40 ? safeInt(p[40], -1) : -1;
				}
			}
		} else {
			tabIdx = 0;
			aboutOpen = false;
			for (line in lines) {
				if (line == "") continue;
				var p = line.split("\t");
				rowData.push(["val", safeStr(p[0]), p.length > 1 ? safeStr(p[1]) : ""]);
			}
		}
		if (selRow < scrollTop) scrollTop = selRow;
		var isRadIdle = !aboutOpen && tabIdx == 4 && radCalStage == 0;
		var calSummary = !aboutOpen && tabIdx == 4 && radSub == 0 && radCalStage == 13;
		var maxVis = calSummary ? 4 : (isRadIdle || rowData.length > 7 ? 8 : 7);
		if (selRow >= scrollTop + maxVis) scrollTop = selRow - maxVis + 1;
		if (scrollTop < 0) scrollTop = 0;
		if (prevTabIdx != tabIdx) {
			animFocusY = -1;
			for (i in 0...MAX_VIS_ROWS) { togInit[i] = false; sldInit[i] = false; }
		}
		dirtyAnim = true;
		dbgPhase = "redraw";
		redraw();
	}

	function gradFill(g:Graphics, c0:Int, c1:Int, a0:Float, a1:Float, x:Float, y:Float, w:Float, h:Float, angle = 0.0) {
		var m = new Matrix();
		m.createGradientBox(w, h, angle, x, y);
		g.beginGradientFill(GradientType.LINEAR, [c0, c1], [a0, a1], [0, 255], m);
	}

	// Scaleform GFx lacks Graphics.drawRoundRectComplex; draw selective corner radii with curveTo.
	function roundRectComplex(g:Graphics, x:Float, y:Float, w:Float, h:Float, tl:Float, tr:Float, bl:Float, br:Float) {
		g.moveTo(x + tl, y);
		g.lineTo(x + w - tr, y);
		if (tr > 0) g.curveTo(x + w, y, x + w, y + tr);
		g.lineTo(x + w, y + h - br);
		if (br > 0) g.curveTo(x + w, y + h, x + w - br, y + h);
		g.lineTo(x + bl, y + h);
		if (bl > 0) g.curveTo(x, y + h, x, y + h - bl);
		g.lineTo(x, y + tl);
		if (tl > 0) g.curveTo(x, y, x + tl, y);
	}

	function hideRight() {
		tfRightTitle.visible = false;
		tfRightSub.visible = false;
		tfRightNote.visible = false;
		ctrlView.visible = false;
		tfRadAlert.visible = false;
		for (i in 0...6) { tfStatSmall[i].visible = false; tfStatBig[i].visible = false; }
		for (i in 0...5) { tfSumLeft[i].visible = false; tfSumRight[i].visible = false; }
		for (i in 0...4) { tfRadioBarsLbl[i].visible = false; tfRadioBarsVal[i].visible = false; }
		for (i in 0...2) tfGimbalLbl[i].visible = false;
		for (i in 0...8) tfRcBtns[i].visible = false;
		for (p in tfPreview) p.visible = false;
		for (i in 0...6) tfRadAux[i].visible = false;
		for (i in 0...8) tfRadRaw[i].visible = false;
		for (i in 0...8) tfRadMeta[i].visible = false;
		tfCamAngle.visible = false;
		tfCamFov.visible = false;
		tfCurveMax.visible = false;
		heroWrap.visible = false;
		tfAboutTitle.visible = false;
		tfAboutBody.visible = false;
		for (i in 0...2) tfAboutBtns[i].visible = false;
		for (i in 0...3) { tfAboutMetaLbl[i].visible = false; tfAboutMetaVal[i].visible = false; }
	}

	function drawChevron(g:Graphics, cx:Float, cy:Float, dir:Int, col:Int, a:Float) {
		g.lineStyle(2.2, col, a);
		g.moveTo(cx - dir * 3.5, cy - 5.5);
		g.lineTo(cx + dir * 3.5, cy);
		g.lineTo(cx - dir * 3.5, cy + 5.5);
		g.lineStyle();
	}

	function parseFloatCsv(s:String, dst:Array<Float>, def:Float) {
		var parts = safeStr(s).split(",");
		for (i in 0...dst.length) dst[i] = i < parts.length ? safeFloat(parts[i], def) : def;
	}

	function parseIntCsv(s:String, dst:Array<Int>, def:Int) {
		var parts = safeStr(s).split(",");
		for (i in 0...dst.length) dst[i] = i < parts.length ? safeInt(parts[i], def) : def;
	}

	function redraw() {
		var animating = false;
		if (openAnim < 0.998) {
			openAnim += (1.0 - openAnim) * 0.34;
			if (openAnim > 0.995) openAnim = 1.0; else animating = true;
		}
		alpha = openAnim;

		var vg = veil.graphics;
		vg.clear();
		// Rich frosted dark vignette backdrop so glass panel stays legible without DoF flicker
		var mVeil = new Matrix();
		mVeil.createGradientBox(stageW * 1.15, stageH * 1.15, 0, -stageW * 0.075, -stageH * 0.075);
		vg.beginGradientFill(GradientType.RADIAL, [0x140D1A, 0x07040B], [0.62 * openAnim, 0.84 * openAnim], [0, 255], mVeil);
		vg.drawRect(0, 0, stageW, stageH);
		vg.endFill();

		// Responsive uniform scale matching index.html (#stage 1920x1080) with clean margin on narrower aspects
		var refW = (stageW / Math.max(1.0, stageH)) < 1.55 ? 1600.0 : 1920.0;
		var s = Math.min(stageW / refW, stageH / 1080.0);
		stageRoot.scaleX = s;
		stageRoot.scaleY = s;
		stageRoot.x = (stageW - 1920.0 * s) * 0.5;
		stageRoot.y = (stageH - 1080.0 * s) * 0.5 + (1.0 - openAnim) * 14.0 * s;

		// Smooth camera & stick targets
		animRoll += (rcRoll - animRoll) * 0.42;
		animPitch += (rcPitch - animPitch) * 0.42;
		animThr += (rcThr - animThr) * 0.42;
		animYaw += (rcYaw - animYaw) * 0.42;
		animTilt += (uptilt - animTilt) * 0.32;
		animFov += (fov - animFov) * 0.32;
		if (Math.abs(rcRoll - animRoll) > 0.004 || Math.abs(rcPitch - animPitch) > 0.004 ||
			Math.abs(rcThr - animThr) > 0.004 || Math.abs(rcYaw - animYaw) > 0.004 ||
			Math.abs(uptilt - animTilt) > 0.05 || Math.abs(fov - animFov) > 0.05) {
			animating = true;
		} else {
			animRoll = rcRoll; animPitch = rcPitch; animThr = rcThr; animYaw = rcYaw;
			animTilt = uptilt; animFov = fov;
		}

		// Centered frame: width 1440 (x = 240), total height ~824 (y = 128)
		var fx:Float = 240;
		var fy:Float = 128;
		var fw:Float = 1440;

		var cg = chrome.graphics;
		cg.clear();

		// .brand { display: flex; align-items: center; gap: 22px; margin-bottom: 30px; }
		fmt(tfBrand, fHeadBold, 74, COL_WHITE, TextFormatAlign.LEFT);
		tfBrand.x = fx - 2; tfBrand.y = fy - 12;
		tfBrand.width = tfBrand.textWidth + 24;
		tfBrand.height = tfBrand.textHeight + 14;

		var px = fx + tfBrand.textWidth + 22; // gap: 22px
		fmt(tfBadge, fHeadSemi, 20, COL_WHITE, TextFormatAlign.CENTER);
		// .brand .pill b { font: 600 20px/1 var(--head); padding: 6px 10px; border-radius: 6px; }
		var badgeW = tfBadge.textWidth + 24; // 10px L + 10px R + 4px gutter
		var badgeH = tfBadge.textHeight + 12; // 6px T + 6px B
		var badgeY = fy + 2;
		gradFill(cg, COL_PINK, COL_ORANGE, 1.0, 1.0, px, badgeY, badgeW, badgeH);
		cg.drawRoundRect(px, badgeY, badgeW, badgeH, 6, 6);
		cg.endFill();
		tfBadge.x = px; tfBadge.width = badgeW;
		centerTf(tfBadge, badgeY, badgeH);

		fmt(tfSubBadge, fHeadSemi, 20, COL_WHITE, TextFormatAlign.LEFT, 0.85);
		tfSubBadge.x = px; tfSubBadge.y = badgeY + badgeH + 4; // gap: 4px
		tfSubBadge.width = 220; tfSubBadge.height = tfSubBadge.textHeight + 10;

		// Top-right ABOUT pill button (.about-btn { height: 48px; padding: 0 20px; border-radius: 10px; }) + (i) icon
		var abW = 132.0; var abH = 48.0;
		var abX = fx + fw - abW; var abY = fy + 20.0;
		if (aboutOpen) {
			gradFill(cg, COL_PINK, COL_ORANGE, 1.0, 1.0, abX, abY, abW, abH);
		} else {
			cg.beginFill(COL_GLASS, 0.72);
			cg.lineStyle(1, COL_WHITE, 0.16);
		}
		cg.drawRoundRect(abX, abY, abW, abH, 10, 10);
		cg.endFill();
		cg.lineStyle();
		// Crisp vector (i) icon (circle r=8.5 + stem + top dot)
		var icx = abX + 26.0; var icy = abY + abH * 0.5;
		cg.lineStyle(1.8, COL_WHITE, aboutOpen ? 1.0 : 0.88);
		cg.drawCircle(icx, icy, 8.5);
		cg.moveTo(icx, icy + 3.6); cg.lineTo(icx, icy - 0.6);
		cg.lineStyle();
		cg.beginFill(COL_WHITE, aboutOpen ? 1.0 : 0.88);
		cg.drawCircle(icx, icy - 3.6, 1.1);
		cg.endFill();

		tfAboutBtn.text = LANG_ABOUT[langIdx];
		fmt(tfAboutBtn, fHeadSemi, 22, COL_WHITE, TextFormatAlign.LEFT, aboutOpen ? 1.0 : 0.88);
		tfAboutBtn.x = abX + 43; tfAboutBtn.width = abW - 50;
		centerTf(tfAboutBtn, abY, abH);

		// .tabs { background: rgba(28, 22, 30, 0.62); border-radius: 14px 14px 0 0; padding: 0 12px; height: 76px; }
		var ty = fy + 98;
		var th:Float = 76;
		var tabW:Array<Float> = [];
		var totalTabW = 24.0; // padding: 0 12px
		var locTabs = LANG_TABS[langIdx];
		for (i in 0...TABS.length) {
			var onTab = !aboutOpen && i == tabIdx;
			tfTabs[i].text = locTabs[i];
			fmt(tfTabs[i], onTab ? fHeadBold : fHeadSemi, 34, COL_WHITE, TextFormatAlign.CENTER, onTab ? 1.0 : 0.88);
			if (tfTabs[i].textWidth > TAB_WIDTHS[i] - 18) {
				tfTabs[i].width = TAB_WIDTHS[i] - 8;
				fitText(tfTabs[i], onTab ? fHeadBold : fHeadSemi, 32, 22, COL_WHITE, TextFormatAlign.CENTER, onTab ? 1.0 : 0.88);
			}
			var tw = TAB_WIDTHS[i];
			tabW.push(tw);
			totalTabW += tw;
		}

		// Seamless tabs strip (no outline around tabs, just like index.html)
		cg.beginFill(COL_GLASS, 0.62);
		roundRectComplex(cg, fx, ty, totalTabW, th, 14, 14, 0, 0);
		cg.endFill();

		var tx = fx + 12;
		var targetTabX = tx;
		var targetTabW = tabW[0];
		var scanX = tx;
		for (i in 0...TABS.length) {
			if (i == tabIdx) {
				targetTabX = scanX;
				targetTabW = tabW[i];
			}
			scanX += tabW[i];
		}
		if (prevTabIdx < 0) {
			animTabX = targetTabX;
			animTabW = targetTabW;
		} else {
			animTabX += (targetTabX - animTabX) * 0.36;
			animTabW += (targetTabW - animTabW) * 0.36;
			if (Math.abs(targetTabX - animTabX) > 0.4 || Math.abs(targetTabW - animTabW) > 0.4) {
				animating = true;
			} else {
				animTabX = targetTabX;
				animTabW = targetTabW;
			}
		}
		prevTabIdx = tabIdx;

		// Gliding active tab highlight & underline (dimmed if viewing About)
		if (!aboutOpen) {
			var mTab = new Matrix();
			mTab.createGradientBox(animTabW, th - 6, -Math.PI * 0.5, animTabX, ty);
			cg.beginGradientFill(GradientType.LINEAR, [COL_PINK, COL_PINK, COL_PINK, COL_WHITE], [0.42, 0.16, 0.04, 0.03], [0, 97, 184, 255], mTab);
			cg.drawRect(animTabX, ty, animTabW, th - 6);
			cg.endFill();

			var mLine = new Matrix();
			mLine.createGradientBox(animTabW, 6, 0, animTabX, ty + th - 6);
			cg.beginGradientFill(GradientType.LINEAR, [0xFF3D8B, 0xFF4A80, 0xFF8A3D, 0xFF4A80, 0xFF3D8B], [1, 1, 1, 1, 1], [0, 77, 148, 209, 255], mLine);
			cg.drawRect(animTabX, ty + th - 6, animTabW, 6);
			cg.endFill();
		}

		for (i in 0...TABS.length) {
			var tw = tabW[i];
			tfTabs[i].x = tx; tfTabs[i].width = tw;
			centerTf(tfTabs[i], ty, th);
			tx += tw;
		}

		// .panel { height: 620px; background: var(--glass); border: 1px solid var(--line); border-radius: 0 16px 16px 16px; }
		var py = ty + th;
		var ph:Float = 620;
		cg.beginFill(COL_GLASS, 0.78);
		cg.lineStyle(1, COL_WHITE, 0.14);
		roundRectComplex(cg, fx, py, fw, ph, 0, 16, 16, 16);
		cg.endFill();
		cg.lineStyle();

		// .divider { background: var(--line); margin: 0 0 20px; } inside padding: 44px 0 36px
		cg.beginFill(COL_WHITE, 0.14);
		cg.drawRect(fx + 680, py + 44, 1, ph - 100);
		cg.endFill();

		dbgPhase = "rows";
		try {
			animating = drawLeftRows(fx, py) || animating;
		} catch (e:Dynamic) {
			lastErr = "err[" + dbgPhase + "]: " + errDetail(e);
		}
		dbgPhase = "right";
		try {
			drawRightPane(fx + 681, py, fw - 681, ph);
		} catch (e:Dynamic) {
			if (lastErr == "") lastErr = "err[" + dbgPhase + "]: " + errDetail(e);
		}
		dbgPhase = "footer";
		try {
			drawFooter(fx, py + ph + 18, fw);
		} catch (e:Dynamic) {
			if (lastErr == "") lastErr = "err[" + dbgPhase + "]: " + errDetail(e);
		}
		dirtyAnim = animating || (!aboutOpen && (tabIdx == 1 || (tabIdx == 4 && (radCalStage > 0 || radCalGlow > 0))));
	}

	function drawLeftRows(fx:Float, py:Float):Bool {
		var animating = false;
		var rg = rowsGfx.graphics;
		rg.clear();
		// .left { padding: 0 48px 0 52px; } inside 680px column -> lw = 580px
		var lx = fx + 52;
		var lw:Float = 580;
		var isRad = !aboutOpen && tabIdx == 4;
		for (i in 0...4) tfRadSubPills[i].visible = false;
		tfCalBadge.visible = false;
		tfCalStep.visible = false;
		tfCalTitle.visible = false;
		tfCalSub.visible = false;
		tfCalCd.visible = false;
		tfCalStatL.visible = false;
		tfCalStatR.visible = false;
		for (i in 0...4) tfUbarLbl[i].visible = false;
		for (i in 0...4) tfCalBtns[i].visible = false;
		for (i in 0...2) tfCalWarnBtns[i].visible = false;
		tfCalDialLbl.visible = false;
		for (i in 0...2) tfCalDialSeg[i].visible = false;
		for (i in 0...6) { tfCalSumLbl[i].visible = false; tfCalSumVal[i].visible = false; }

		if (isRad && radCalStage == 0) {
			var sy = py + 34.0;
			var sh = 38.0;
			var spw = 139.0;
			for (i in 0...4) {
				var spx = lx + i * 147.0;
				var on = i == radSub;
				if (on) gradFill(rg, COL_PINK, COL_ORANGE, 1.0, 1.0, spx, sy, spw, sh);
				else rg.beginFill(COL_ROW, 0.78);
				rg.drawRoundRect(spx, sy, spw, sh, 8, 8);
				rg.endFill();
				var ptf = tfRadSubPills[i];
				ptf.visible = true;
				ptf.text = RAD_SUBS[i];
				fmt(ptf, fHeadSemi, 20, COL_WHITE, TextFormatAlign.CENTER, on ? 1.0 : 0.72);
				ptf.x = spx; ptf.width = spw;
				centerTf(ptf, sy, sh);
			}
		}

		dbgPhase = "rows:hide";
		for (i in 0...MAX_VIS_ROWS) {
			tfRowLabels[i].visible = false;
			tfRowVals[i].visible = false;
			for (c in 0...5) tfSegChips[i][c].visible = false;
		}

		// Dedicated Calibration Mode (Stages 1..10 & 12 live capture card, Stage 11 Mode picker, Stage 13 Summary)
		var calCardMode = isRad && radSub == 0 && ((radCalStage >= 1 && radCalStage <= 10) || radCalStage == 12);
		var calModePick = isRad && radSub == 0 && radCalStage == 11;
		var calSummary = isRad && radSub == 0 && radCalStage == 13;
		if (calCardMode || calModePick || calSummary) {
			// Header badge (.cal-badge cyan->pink translucent + 1px #38D9F5@0.45 border) + STEP X / 10
			var bW = radCalStage == 12 ? 176.0 : 168.0;
			var bH = 32.0;
			gradFill(rg, COL_CYAN, COL_PINK, 0.22, 0.24, lx, py + 22, bW, bH);
			rg.lineStyle(1, COL_CYAN, 0.45);
			rg.drawRoundRect(lx, py + 22, bW, bH, 7, 7);
			rg.endFill();
			rg.lineStyle();
			tfCalBadge.visible = true;
			tfCalBadge.text = radCalStage == 12 ? "GIMBAL DIAL SETUP" : "CALIBRATION MODE";
			fmt(tfCalBadge, fHeadBold, 18, COL_WHITE, TextFormatAlign.CENTER);
			tfCalBadge.x = lx; tfCalBadge.width = bW;
			centerTf(tfCalBadge, py + 22, bH);

			tfCalStep.visible = true;
			tfCalStep.text = radCalStage <= 10 ? ("STEP " + radCalStage + " / 10")
				: (radCalStage == 11 ? "STICK MODE" : (radCalStage == 12 ? "GIMBAL DIAL" : "COMPLETE"));
			fmt(tfCalStep, fHeadSemi, 20, COL_CYAN, TextFormatAlign.RIGHT);
			tfCalStep.x = lx + lw - 200; tfCalStep.width = 200;
			centerTf(tfCalStep, py + 22, bH);
		}

		if (calCardMode) {
			var cardY = py + 62.0;
			var cardH = radCalStage == 12 ? 248.0 : (radCalAlert ? 364.0 : 292.0);
			rg.beginFill(0x0C0910, 0.72);
			rg.lineStyle(1, COL_WHITE, 0.15);
			rg.drawRoundRect(lx, cardY, lw, cardH, 12, 12);
			rg.endFill();
			rg.lineStyle();

			tfCalTitle.visible = true;
			tfCalTitle.text = up(radCalTitle);
			fmt(tfCalTitle, fHeadBold, 34, COL_WHITE, TextFormatAlign.LEFT);
			tfCalTitle.x = lx + 24; tfCalTitle.y = cardY + 18; tfCalTitle.width = lw - 48;
			tfCalTitle.height = tfCalTitle.textHeight + 8;

			tfCalSub.visible = true;
			tfCalSub.text = radCalHint;
			fmt(tfCalSub, fBody, 18, COL_WHITE, TextFormatAlign.LEFT, 0.82);
			tfCalSub.x = lx + 24; tfCalSub.y = cardY + 58; tfCalSub.width = lw - 48;
			tfCalSub.height = tfCalSub.textHeight + 6;

			// .cal-mbar (12px) + borderless .cal-cd (28px bold cyan/teal digit)
			var mY = cardY + 94.0;
			var cdW = 38.0;
			var barW = lw - 48 - cdW - 10;
			rg.beginFill(COL_WHITE, 0.12);
			rg.drawRoundRect(lx + 24, mY + 8, barW, 12, 6, 6);
			rg.endFill();
			if (radCalPct > 0) {
				var fillW = Math.max(8.0, barW * (Math.min(100, radCalPct) / 100.0));
				if (radCalDone) rg.beginFill(COL_TEAL, 1.0);
				else gradFill(rg, COL_CYAN, COL_PINK, 1.0, 1.0, lx + 24, mY + 8, fillW, 12);
				rg.drawRoundRect(lx + 24, mY + 8, fillW, 12, 6, 6);
				rg.endFill();
			}
			tfCalCd.visible = true;
			tfCalCd.text = Std.string(radCalSecs);
			fmt(tfCalCd, fHeadBold, 28, radCalDone ? COL_TEAL : COL_CYAN, TextFormatAlign.RIGHT);
			tfCalCd.x = lx + lw - 24 - cdW; tfCalCd.width = cdW;
			centerTf(tfCalCd, mY - 2, 30);

			tfCalStatL.visible = true;
			tfCalStatL.text = up(radCalLiveStatus);
			fmt(tfCalStatL, fHeadSemi, 17, radCalDone ? COL_TEAL : COL_CYAN, TextFormatAlign.LEFT);
			tfCalStatL.x = lx + 24; tfCalStatL.y = mY + 34; tfCalStatL.width = lw - 140;
			tfCalStatL.height = tfCalStatL.textHeight + 6;

			tfCalStatR.visible = true;
			tfCalStatR.text = radCalStage == 12
				? (radCalDone ? "SAVING..." : "LISTENING")
				: (radCalPct > 0 ? (radCalPct + "%") : "LISTENING");
			fmt(tfCalStatR, fHeadSemi, 17, radCalDone ? COL_TEAL : COL_CYAN, TextFormatAlign.RIGHT);
			tfCalStatR.x = lx + lw - 124; tfCalStatR.y = mY + 34; tfCalStatR.width = 100;
			tfCalStatR.height = tfCalStatR.textHeight + 6;

			// 4 Universal Liftoff bars (.ubar-track: 22px tall, 4px radius, cyan border/tint, center line, 4x18 thumb)
			var uY = mY + 66.0;
			if (radCalStage == 12) {
				tfUbarLbl[0].visible = true;
				tfUbarLbl[0].text = "GIMBAL DIAL";
				fmt(tfUbarLbl[0], fHeadSemi, 16, COL_CYAN, TextFormatAlign.LEFT);
				tfUbarLbl[0].x = lx + 24; tfUbarLbl[0].width = 166;
				centerTf(tfUbarLbl[0], uY, 22);

				var dax = (radGimbalInfo[0] >= 0 && radGimbalInfo[0] < 8) ? radGimbalInfo[0] : 4;
				var dVal = radRawAxes[dax];
				var dPct = Math.max(0.0, Math.min(1.0, (dVal + 1.0) * 0.5));
				var tbX = lx + 196; var tbW = lw - 220;
				rg.beginFill(COL_CYAN, 0.22);
				rg.lineStyle(1, COL_CYAN, 0.75);
				rg.drawRoundRect(tbX, uY, tbW, 22, 4, 4);
				rg.endFill();
				rg.lineStyle();
				rg.beginFill(COL_WHITE, 0.35);
				rg.drawRect(tbX + tbW * 0.5 - 0.75, uY + 1, 1.5, 20);
				rg.endFill();
				var dfL = Math.min(0.5, dPct); var dfR = Math.max(0.5, dPct);
				if (dfR - dfL > 0.004) {
					gradFill(rg, COL_CYAN, 0x6EE7B7, 0.88, 0.88, tbX + tbW * dfL, uY + 2, tbW * (dfR - dfL), 18);
					rg.drawRoundRect(tbX + tbW * dfL, uY + 2, tbW * (dfR - dfL), 18, 2, 2);
					rg.endFill();
				}
				rg.beginFill(COL_WHITE, 1.0);
				rg.drawRoundRect(tbX + tbW * dPct - 2, uY + 2, 4, 18, 2, 2);
				rg.endFill();

				// Dial hardware row cleanly anchored at py + 248..286 (screen y = 550..588)
				var dRowY = cardY + 186.0;
				rg.beginFill(COL_WHITE, 0.10);
				rg.drawRect(lx + 24, dRowY - 8, lw - 48, 1);
				rg.endFill();
				tfCalDialLbl.visible = true;
				fmt(tfCalDialLbl, fHeadSemi, 19, COL_WHITE, TextFormatAlign.LEFT, 0.62);
				tfCalDialLbl.x = lx + 24; tfCalDialLbl.width = 240;
				centerTf(tfCalDialLbl, dRowY, 38);
				var hwOpts = ["SCROLL", "SLIDER"];
				var isAna = radGimbalInfo[2] == 1;
				var scx = lx + lw - 24;
				var k = 1;
				while (k >= 0) {
					var onSeg = (isAna ? 1 : 0) == k;
					tfCalDialSeg[k].visible = true;
					tfCalDialSeg[k].text = hwOpts[k];
					fmt(tfCalDialSeg[k], fHeadSemi, 19, onSeg ? 0x1A1220 : COL_WHITE, TextFormatAlign.CENTER, onSeg ? 1.0 : 0.78);
					var cw = Math.max(82.0, tfCalDialSeg[k].textWidth + 28.0);
					scx -= cw;
					rg.beginFill(COL_WHITE, onSeg ? 1.0 : 0.08);
					rg.drawRoundRect(scx, dRowY, cw, 38, 6, 6);
					rg.endFill();
					tfCalDialSeg[k].x = scx; tfCalDialSeg[k].width = cw;
					centerTf(tfCalDialSeg[k], dRowY, 38);
					scx -= 8;
					k--;
				}
			} else {
				var uLabels = ["LEFT HORIZONTAL", "LEFT VERTICAL", "RIGHT HORIZONTAL", "RIGHT VERTICAL"];
				for (i in 0...4) {
					var act = i == radUbarActIdx;
					tfUbarLbl[i].visible = true;
					tfUbarLbl[i].text = uLabels[i];
					fmt(tfUbarLbl[i], fHeadSemi, 15, act ? COL_CYAN : COL_WHITE, TextFormatAlign.LEFT, act ? 1.0 : 0.72);
					tfUbarLbl[i].x = lx + 24; tfUbarLbl[i].width = 166;
					centerTf(tfUbarLbl[i], uY, 22);

					var tbX = lx + 196; var tbW = lw - 220;
					var fMn = Math.max(0.0, Math.min(1.0, (radUbarMin[i] + 1.0) * 0.5));
					var fMx = Math.max(fMn, Math.min(1.0, (radUbarMax[i] + 1.0) * 0.5));
					var fP = Math.max(0.0, Math.min(1.0, (radUbarVal[i] + 1.0) * 0.5));

					rg.beginFill(COL_CYAN, act ? 0.22 : 0.14);
					rg.lineStyle(1, COL_CYAN, act ? 0.75 : 0.28);
					rg.drawRoundRect(tbX, uY, tbW, 22, 4, 4);
					rg.endFill();
					rg.lineStyle();
					rg.beginFill(COL_WHITE, 0.35);
					rg.drawRect(tbX + tbW * 0.5 - 0.75, uY + 1, 1.5, 20);
					rg.endFill();
					if (fMx - fMn > 0.02) {
						rg.beginFill(COL_CYAN, 0.22);
						rg.drawRect(tbX + tbW * fMn, uY + 1, Math.max(2.0, tbW * (fMx - fMn)), 20);
						rg.endFill();
					}
					var fL = Math.min(0.5, fP); var fR = Math.max(0.5, fP);
					if (fR - fL > 0.004) {
						gradFill(rg, COL_CYAN, 0x6EE7B7, 0.88, 0.88, tbX + tbW * fL, uY + 2, tbW * (fR - fL), 18);
						rg.drawRoundRect(tbX + tbW * fL, uY + 2, tbW * (fR - fL), 18, 2, 2);
						rg.endFill();
					}
					rg.beginFill(COL_WHITE, 1.0);
					rg.drawRoundRect(tbX + tbW * fP - 2, uY + 2, 4, 18, 2, 2);
					rg.endFill();
					uY += 29.0;
				}
				if (radCalAlert) {
					var wy = py + 360.0; // matches 662..700 in menu.rs
					var wbW = (lw - 60.0) * 0.5;
					var wNames = ["USE CURRENT CENTER", "+2% DEADZONE"];
					for (i in 0...2) {
						var wx = lx + 24 + i * (wbW + 12.0);
						var wFocus = (selRow == i);
						if (wFocus || i == 0) gradFill(rg, wFocus ? COL_PINK : COL_AMBER, COL_ORANGE, 0.92, 0.92, wx, wy, wbW, 38);
						else {
							rg.beginFill(COL_ROW, 0.85);
							rg.lineStyle(1, COL_AMBER, 0.65);
						}
						rg.drawRoundRect(wx, wy, wbW, 38, 7, 7);
						rg.endFill();
						rg.lineStyle();
						tfCalWarnBtns[i].visible = true;
						tfCalWarnBtns[i].text = wNames[i];
						fmt(tfCalWarnBtns[i], fHeadSemi, 17, COL_WHITE, TextFormatAlign.CENTER);
						tfCalWarnBtns[i].x = wx; tfCalWarnBtns[i].width = wbW;
						centerTf(tfCalWarnBtns[i], wy, 38);
					}
				}
			}

			// Bottom compact left-aligned calibration buttons (py + 462..504 = screen y 764..806)
			var actRows:Array<Array<String>> = [];
			var actRowIdxs:Array<Int> = [];
			for (idx in 0...rowData.length) {
				var lbl = safeStr(rowData[idx][1]);
				if (radCalAlert && (lbl.indexOf("Use current center") >= 0 || lbl.indexOf("Increase dead zone") >= 0)) continue;
				actRows.push(rowData[idx]);
				actRowIdxs.push(idx);
			}
			var nBtn = actRows.length;
			if (nBtn > 0) {
				var bGap = 10.0;
				var bw = radCalStage == 12 ? 138.0 : 114.0;
				var by = py + 462.0;
				var bh = 42.0;
				for (i in 0...nBtn) {
					var bx = lx + i * (bw + bGap);
					var lblU = up(safeStr(actRows[i][1]));
					var isCancel = lblU.indexOf("CANCEL") >= 0 || lblU.indexOf("ABORT") >= 0;
					var isFocus = actRowIdxs[i] == selRow;
					if (isFocus && (inputDev != "kb" || lblU.indexOf("CONFIRM") >= 0 || !isCancel)) {
						// Active keyboard/gamepad focus outline or highlight (Cancel stays muted ghost until highlighted)
						rg.beginFill(COL_ROW, 0.90);
						rg.lineStyle(1.5, COL_PINK, 0.92);
					} else if (isCancel) {
						rg.beginFill(COL_ROW, 0.15);
						rg.lineStyle(1, COL_WHITE, isFocus ? 0.55 : 0.16);
					} else {
						rg.beginFill(COL_ROW, 0.72);
						rg.lineStyle(1, COL_WHITE, 0.16);
					}
					rg.drawRoundRect(bx, by, bw, bh, 8, 8);
					rg.endFill();
					rg.lineStyle();
					var bt = tfCalBtns[i];
					bt.visible = true;
					bt.text = lblU == "BACK" ? "<- BACK" : lblU;
					fitText(bt, fHeadSemi, 20, 14, COL_WHITE, TextFormatAlign.CENTER, isCancel && !isFocus ? 0.62 : 0.92);
					bt.x = bx; bt.width = bw;
					centerTf(bt, by, bh);
				}
			}

			dbgPhase = "rows:caption";
			tfCaption.x = lx; tfCaption.y = py + 532; tfCaption.width = lw;
			tfCaption.text = up(captionText);
			fmt(tfCaption, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfCaption.height = Math.max(48.0, tfCaption.textHeight + 14);
			return animating;
		}

		// Stage 13 summary box above action rows
		if (calSummary) {
			var sx = lx; var sy = py + 62.0; var sw = lw; var sh = 172.0;
			rg.beginFill(0x0B0910, 0.56);
			rg.lineStyle(1, COL_WHITE, 0.14);
			rg.drawRoundRect(sx, sy, sw, sh, 12, 12);
			rg.endFill();
			rg.lineStyle();

			var axName = function(ch:Int):String {
				return (ch >= 0 && ch < 4 && radStickAxes[ch] >= 0) ? ("AXIS " + (radStickAxes[ch] + 1)) : ("AXIS " + ([1, 2, 3, 4][ch]));
			};
			var gTxt = (radGimbalInfo[0] >= 0) ? ("AXIS " + (radGimbalInfo[0] + 1)) : "NONE";
			var sumPairs = [
				["STICK MODE", "MODE " + radStickMode],
				["ROLL", axName(0)],
				["PITCH", axName(1)],
				["THROTTLE", axName(2)],
				["YAW", axName(3)],
				["GIMBAL DIAL", gTxt],
			];
			var cw = (sw - 40 - 20) / 3.0;
			for (i in 0...6) {
				var col = i % 3;
				var rIdx = Std.int(i / 3);
				var cx = sx + 20 + col * (cw + 10);
				var cy = sy + 18 + rIdx * 74;
				rg.beginFill(COL_WHITE, 0.06);
				rg.drawRoundRect(cx, cy, cw, 62, 8, 8);
				rg.endFill();
				tfCalSumLbl[i].visible = true;
				tfCalSumLbl[i].text = sumPairs[i][0];
				fmt(tfCalSumLbl[i], fHeadMed, 16, COL_WHITE, TextFormatAlign.LEFT, 0.62);
				tfCalSumLbl[i].x = cx + 12; tfCalSumLbl[i].y = cy + 8; tfCalSumLbl[i].width = cw - 24; tfCalSumLbl[i].height = 20;

				tfCalSumVal[i].visible = true;
				tfCalSumVal[i].text = sumPairs[i][1];
				fmt(tfCalSumVal[i], fHeadSemi, 22, COL_WHITE, TextFormatAlign.LEFT);
				tfCalSumVal[i].x = cx + 12; tfCalSumVal[i].y = cy + 28; tfCalSumVal[i].width = cw - 24; tfCalSumVal[i].height = 28;
			}
		}

		var top = calSummary ? (py + 250.0)
			: (calModePick ? (py + 76.0)
			: (isRad ? (py + 86.0) : (py + 44.0)));
		var compact = calSummary || calModePick || isRad || rowData.length > 7;
		var rh:Float = calSummary ? 50.0 : (calModePick ? 54.0 : (isRad ? 50.0 : (compact ? 52.0 : 60.0)));
		var gap:Float = calSummary || calModePick ? 8.0 : (isRad || compact ? 6.0 : 8.0);
		var maxVis = calSummary ? 4 : (calModePick ? 6 : (compact ? 8 : 7));

		dbgPhase = "rows:cards";
		var end = Std.int(Math.min(rowData.length, scrollTop + maxVis));
		// First pass: dark glass card backgrounds + gliding active highlight pill
		for (idx in scrollTop...end) {
			var slot = idx - scrollTop;
			var ry = top + slot * (rh + gap);
			rg.beginFill(COL_ROW, 0.72);
			rg.drawRoundRect(lx, ry, lw, rh, 9, 9);
			rg.endFill();
		}
		dbgPhase = "rows:focus";
		if (selRow >= scrollTop && selRow < end) {
			var targetFocusY = top + (selRow - scrollTop) * (rh + gap);
			if (animFocusY < 0) {
				animFocusY = targetFocusY;
			} else {
				animFocusY += (targetFocusY - animFocusY) * 0.38;
				if (Math.abs(targetFocusY - animFocusY) > 0.35) animating = true;
				else animFocusY = targetFocusY;
			}
			gradFill(rg, COL_PINK, COL_ORANGE, 1.0, 1.0, lx, animFocusY, lw, rh);
			rg.drawRoundRect(lx, animFocusY, lw, rh, 9, 9);
			rg.endFill();
		}

		dbgPhase = "rows:items";
		for (idx in scrollTop...end) {
			var slot = idx - scrollTop;
			var ry = top + slot * (rh + gap);
			var row = rowData[idx];
			var kind = safeStr(row[0]);
			var label = safeStr(row[1]);
			var val = safeStr(row[2]);
			var focused = idx == selRow;

			var ltf = tfRowLabels[slot];
			var vtf = tfRowVals[slot];
			ltf.visible = true;
			ltf.text = up(label);
			ltf.x = lx + 22;

			var maxLabelSize = compact ? 28 : 32;
			if (kind == "tog") {
				var on = val == "1";
				var targetT = on ? 1.0 : 0.0;
				if (!togInit[slot]) {
					togInit[slot] = true;
					animTogs[slot] = targetT;
				} else {
					animTogs[slot] += (targetT - animTogs[slot]) * 0.36;
					if (Math.abs(targetT - animTogs[slot]) > 0.005) animating = true;
					else animTogs[slot] = targetT;
				}
				var tt = animTogs[slot];
				ltf.width = lw - 116;
				fitText(ltf, fHeadSemi, maxLabelSize, 20, COL_WHITE, TextFormatAlign.LEFT);
				centerTf(ltf, ry, rh);

				var sw = 58.0; var sh = 32.0;
				var sx = lx + lw - 22 - sw;
				var sy = ry + (rh - sh) * 0.5;
				rg.beginFill(focused ? (on ? COL_WHITE : 0x000000) : (on ? COL_TEAL : COL_WHITE), focused && !on ? 0.22 : (on ? 1.0 : 0.18));
				rg.drawRoundRect(sx, sy, sw, sh, 32, 32);
				rg.endFill();
				rg.beginFill(focused && on ? COL_PINK : COL_WHITE, 1.0);
				rg.drawCircle(sx + 16 + tt * (sw - 32), sy + 16, 12);
				rg.endFill();
			} else if (kind == "chk") {
				var on = val == "1";
				ltf.width = lw - (on ? 148 : 44);
				fitText(ltf, fHeadSemi, maxLabelSize, 20, COL_WHITE, TextFormatAlign.LEFT);
				centerTf(ltf, ry, rh);
				if (on) {
					vtf.visible = true;
					vtf.text = "SELECTED";
					fmt(vtf, fHeadSemi, 26, COL_WHITE, TextFormatAlign.RIGHT, focused ? 1.0 : 0.62);
					vtf.x = lx + lw - 148; vtf.width = 126;
					centerTf(vtf, ry, rh);
				}
			} else if (kind == "sld") {
				ltf.width = lw - 324;
				fitText(ltf, fHeadSemi, maxLabelSize, 20, COL_WHITE, TextFormatAlign.LEFT);
				centerTf(ltf, ry, rh);
				var sp = val.split("|");
				var targetFrac = safeFloat(sp[0], 0) / 1000.0;
				if (targetFrac < 0) targetFrac = 0; if (targetFrac > 1) targetFrac = 1;
				if (!sldInit[slot]) {
					sldInit[slot] = true;
					animSlds[slot] = targetFrac;
				} else {
					animSlds[slot] += (targetFrac - animSlds[slot]) * 0.36;
					if (Math.abs(targetFrac - animSlds[slot]) > 0.003) animating = true;
					else animSlds[slot] = targetFrac;
				}
				var frac = animSlds[slot];
				var disp = sp.length > 1 ? safeStr(sp[1]) : "";
				var tx = lx + lw - 22 - 72 - 16 - 200; // .slider { min-width: 300px; gap: 16px; b min-width: 72px; }
				var tw = 200.0;
				var ty = ry + rh * 0.5;
				rg.beginFill(COL_WHITE, 0.18);
				rg.drawRoundRect(tx, ty - 3, tw, 6, 3, 3);
				rg.endFill();
				if (frac > 0.01) {
					if (focused) rg.beginFill(COL_WHITE, 1.0);
					else gradFill(rg, COL_PINK, COL_ORANGE, 1.0, 1.0, tx, ty - 3, tw * frac, 6);
					rg.drawRoundRect(tx, ty - 3, tw * frac, 6, 3, 3);
					rg.endFill();
				}
				rg.beginFill(COL_WHITE, 1.0);
				rg.drawCircle(tx + tw * frac, ty, 9);
				rg.endFill();

				vtf.visible = true;
				vtf.text = up(disp);
				vtf.x = lx + lw - 22 - 80; vtf.width = 80;
				fitText(vtf, fHeadSemi, 26, 18, COL_WHITE, TextFormatAlign.RIGHT, 1.0);
				centerTf(vtf, ry, rh);
			} else if (kind == "seg") {
				// .seg i { font: 600 22px/1 var(--head); padding: 9px 14px; border-radius: 6px; }
				var sp = val.split("|");
				var active = safeInt(sp[0], 0);
				var opts = sp.length > 1 ? safeStr(sp[1]).split(",") : [];
				var chipFont = opts.length > 4 ? 20 : 22;
				var cx = lx + lw - 22;
				var chipH = compact ? 34.0 : 40.0;
				var cy = ry + (rh - chipH) * 0.5;
				var j = opts.length - 1;
				while (j >= 0 && j < 5) {
					var o = safeStr(opts[j]);
					var chTf = tfSegChips[slot][j];
					var isOn = j == active;
					chTf.visible = true;
					chTf.text = up(o);
					fmt(chTf, fHeadSemi, chipFont, isOn ? 0x1A1220 : COL_WHITE, TextFormatAlign.CENTER, isOn ? 1.0 : (focused ? 1.0 : 0.7));
					var cw = Math.max(44.0, chTf.textWidth + 28.0);
					cx -= cw;
					rg.beginFill(isOn ? COL_WHITE : (focused ? 0x000000 : COL_WHITE), isOn ? 1.0 : (focused ? 0.18 : 0.08));
					rg.drawRoundRect(cx, cy, cw, chipH, 6, 6);
					rg.endFill();
					chTf.x = cx; chTf.width = cw;
					centerTf(chTf, cy, chipH);
					cx -= 6;
					j--;
				}
				ltf.width = Math.max(120.0, cx - (lx + 22) - 16);
				fitText(ltf, fHeadSemi, maxLabelSize, 20, COL_WHITE, TextFormatAlign.LEFT);
				centerTf(ltf, ry, rh);
			} else {
				// action / val with crisp vector chevrons (no missing font arrow glyph)
				var isAct = kind == "act";
				var showArrows = kind == "val" && focused;
				var rightPad = (isAct || showArrows) ? 18.0 : 0.0;
				vtf.visible = true;
				vtf.text = up(val);
				vtf.width = lw * 0.44;
				fitText(vtf, fHeadSemi, 26, 18, COL_WHITE, TextFormatAlign.RIGHT, focused ? 1.0 : 0.62);
				var valW = Math.min(lw * 0.44, vtf.textWidth + 10.0);
				ltf.width = Math.max(180.0, lw - valW - rightPad - (showArrows ? 24.0 : 0.0) - 54.0);
				fitText(ltf, fHeadSemi, maxLabelSize, 20, COL_WHITE, TextFormatAlign.LEFT);
				centerTf(ltf, ry, rh);
				vtf.x = lx + lw - 22 - rightPad - valW; vtf.width = valW;
				centerTf(vtf, ry, rh);
				var colChev = COL_WHITE;
				var alChev = focused ? 0.92 : 0.48;
				if (isAct || showArrows) {
					drawChevron(rg, lx + lw - 28, ry + rh * 0.5, 1, colChev, alChev);
				}
				if (showArrows) {
					drawChevron(rg, vtf.x - 10, ry + rh * 0.5, -1, colChev, alChev);
				}
			}
		}

		dbgPhase = "rows:caption";
		tfCaption.x = lx;
		tfCaption.y = py + 532;
		tfCaption.width = lw;
		tfCaption.text = up(captionText);
		fmt(tfCaption, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.62);
		tfCaption.height = Math.max(48.0, tfCaption.textHeight + 14);
		return animating;
	}

	function drawRightPane(rx:Float, py:Float, rw:Float, ph:Float) {
		var g = rightGfx.graphics;
		g.clear();
		hideRight();

		// .right { padding: 0 56px 0 48px; }
		var px = rx + 48;
		var pw = rw - 104;
		var top = py + 44;

		if (aboutOpen) {
			fmt(tfRightTitle, fHeadBold, 44, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true; tfRightTitle.text = "LEONIDAFPV";
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw - 190; tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRadMeta[0], fHeadSemi, 20, COL_CYAN, TextFormatAlign.RIGHT);
			tfRadMeta[0].visible = true; tfRadMeta[0].text = "V0.1 · DERAFPV";
			tfRadMeta[0].x = px + pw - 190; tfRadMeta[0].y = top + 12; tfRadMeta[0].width = 190; tfRadMeta[0].height = tfRadMeta[0].textHeight + 8;

			fmt(tfRightSub, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.65);
			tfRightSub.visible = true; tfRightSub.text = LANG_SUB[langIdx];
			tfRightSub.x = px; tfRightSub.y = top + 50; tfRightSub.width = pw; tfRightSub.height = tfRightSub.textHeight + 10;

			var cy = top + 96.0;
			var ch = 250.0;
			g.beginFill(0x0B0910, 0.45);
			g.lineStyle(1, COL_WHITE, 0.14);
			g.drawRoundRect(px, cy, pw, ch, 14, 14);
			g.endFill();
			g.lineStyle();

			// White rounded QR code box (156x156) drawn cleanly in pure vector modules
			var qBox = 156.0;
			var qx = px + 24.0;
			var qy = cy + (ch - qBox) * 0.5;
			g.beginFill(0xFFFFFF, 1.0);
			g.drawRoundRect(qx, qy, qBox, qBox, 10, 10);
			g.endFill();
			var cell = 6.0;
			var qox = qx + 15.0;
			var qoy = qy + 15.0;
			var drawFinder = function(fx0:Int, fy0:Int) {
				for (yy in 0...7) for (xx in 0...7) {
					if (xx == 0 || xx == 6 || yy == 0 || yy == 6 || (xx >= 2 && xx <= 4 && yy >= 2 && yy <= 4)) {
						g.beginFill(0x14111A, 1.0);
						g.drawRect(qox + (fx0 + xx) * cell, qoy + (fy0 + yy) * cell, cell, cell);
						g.endFill();
					}
				}
			};
			drawFinder(0, 0); drawFinder(14, 0); drawFinder(0, 14);
			for (t in 0...3) {
				var p = 8 + t * 2;
				g.beginFill(0x14111A, 1.0);
				g.drawRect(qox + p * cell, qoy + 6 * cell, cell, cell);
				g.drawRect(qox + 6 * cell, qoy + p * cell, cell, cell);
				g.endFill();
			}
			var qBits = "1011001110101101010011010110110010101101011001101011010110101011";
			var qk = 0;
			for (yy in 8...20) {
				for (xx in 8...20) {
					var bit = qBits.charAt(qk % qBits.length) == "1";
					qk++;
					if ((xx == 14 && yy == 14) || bit) {
						if (!((xx > 13 && yy > 13 && xx < 17 && yy < 17) && ((xx + yy) % 2 == 1))) {
							g.beginFill(0x14111A, 1.0);
							g.drawRect(qox + xx * cell, qoy + yy * cell, cell, cell);
							g.endFill();
						}
					}
				}
			}

			var bx = qx + qBox + 24.0;
			var bw = px + pw - 24.0 - bx;
			tfAboutTitle.visible = true;
			tfAboutTitle.text = LANG_TIP_TITLE[langIdx];
			fmt(tfAboutTitle, fHeadBold, 26, COL_WHITE, TextFormatAlign.LEFT);
			tfAboutTitle.x = bx; tfAboutTitle.y = cy + 26; tfAboutTitle.width = bw; tfAboutTitle.height = 34;

			tfAboutBody.visible = true;
			tfAboutBody.text = LANG_TIP_BODY[langIdx];
			fmt(tfAboutBody, fBody, 16, COL_WHITE, TextFormatAlign.LEFT, 0.85);
			tfAboutBody.x = bx; tfAboutBody.y = cy + 60; tfAboutBody.width = bw; tfAboutBody.height = 114;

			var aBtns = ["KO-FI.COM/DERAFPV", "PATREON.COM/DERAFPV"];
			var abw = (bw - 12.0) * 0.5;
			for (i in 0...2) {
				var ax = bx + i * (abw + 12.0);
				var ay = cy + ch - 52.0;
				if (i == 0) gradFill(g, COL_PINK, COL_ORANGE, 1.0, 1.0, ax, ay, abw, 36);
				else {
					g.beginFill(COL_WHITE, 0.08);
					g.lineStyle(1, COL_WHITE, 0.22);
				}
				g.drawRoundRect(ax, ay, abw, 36, 8, 8);
				g.endFill();
				g.lineStyle();
				tfAboutBtns[i].visible = true;
				tfAboutBtns[i].text = aBtns[i];
				fitText(tfAboutBtns[i], fHeadSemi, 18, 13, COL_WHITE, TextFormatAlign.CENTER);
				tfAboutBtns[i].x = ax; tfAboutBtns[i].width = abw;
				centerTf(tfAboutBtns[i], ay, 36);
			}

			// 3 Metadata columns below Support card with single shared top divider (.about-meta)
			var my = cy + ch + 22.0;
			var mw = (pw - 24.0) / 3.0;
			g.beginFill(COL_WHITE, 0.14);
			g.drawRect(px, my, pw, 1);
			g.endFill();
			var mPairs = [
				["CREATOR", "DERAFPV"],
				["VERSION", "V0.1 (PROTO)"],
				["LANGUAGE", up(LANG_NAMES[langIdx])],
			];
			for (i in 0...3) {
				var mx = px + i * (mw + 12.0);
				tfAboutMetaLbl[i].visible = true;
				tfAboutMetaLbl[i].text = mPairs[i][0];
				fmt(tfAboutMetaLbl[i], fHeadMed, 16, COL_WHITE, TextFormatAlign.LEFT, 0.62);
				tfAboutMetaLbl[i].x = mx; tfAboutMetaLbl[i].y = my + 16; tfAboutMetaLbl[i].width = mw; tfAboutMetaLbl[i].height = 20;

				tfAboutMetaVal[i].visible = true;
				tfAboutMetaVal[i].text = mPairs[i][1];
				fitText(tfAboutMetaVal[i], fHeadSemi, 22, 16, COL_WHITE, TextFormatAlign.LEFT);
				tfAboutMetaVal[i].x = mx; tfAboutMetaVal[i].y = my + 40; tfAboutMetaVal[i].width = mw; tfAboutMetaVal[i].height = 28;
			}

			fmt(tfRightNote, fHeadMed, 16, COL_WHITE, TextFormatAlign.LEFT, 0.54);
			tfRightNote.visible = true;
			tfRightNote.text = "PLACEHOLDER LINKS · SWAP BEFORE PUBLIC RELEASE";
			tfRightNote.x = px; tfRightNote.y = my + 86; tfRightNote.width = pw; tfRightNote.height = 24;
		} else if (tabIdx == 0) {
			// FLY SUMMARY
			fmt(tfRightTitle, fHeadBold, 44, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true; tfRightTitle.text = up(droneTitle);
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw; tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRightSub, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.visible = true; tfRightSub.text = up(flightState);
			tfRightSub.x = px; tfRightSub.y = top + 50; tfRightSub.width = pw; tfRightSub.height = tfRightSub.textHeight + 10;

			var sumRows = [
				["FLIGHT MODE", up(modeLabel)],
				["OSD", up(osdLabel)],
				["CAMERA", up(camSummary)],
				["VIDEO", up(videoSummary)],
				["RADIO", up(radioName)],
			];
			var sy = top + 114;
			for (i in 0...sumRows.length) {
				fmt(tfSumLeft[i], fHeadMed, 24, COL_WHITE, TextFormatAlign.LEFT, 0.62);
				tfSumLeft[i].visible = true; tfSumLeft[i].text = sumRows[i][0];
				tfSumLeft[i].x = px; tfSumLeft[i].y = sy; tfSumLeft[i].width = 220; tfSumLeft[i].height = tfSumLeft[i].textHeight + 8;

				fmt(tfSumRight[i], fHeadSemi, 28, COL_WHITE, TextFormatAlign.RIGHT);
				tfSumRight[i].visible = true; tfSumRight[i].text = sumRows[i][1];
				tfSumRight[i].x = px + 200; tfSumRight[i].y = sy - 3; tfSumRight[i].width = pw - 200; tfSumRight[i].height = tfSumRight[i].textHeight + 8;

				if (i == 4) {
					g.beginFill(radioConn ? COL_GREEN : COL_RED, 1.0);
					g.drawCircle(px + pw - tfSumRight[i].textWidth - 18, sy + 14, 6);
					g.endFill();
				}
				g.beginFill(COL_WHITE, 0.14);
				g.drawRect(px, sy + 44, pw, 1);
				g.endFill();
				sy += 60;
			}
		} else if (tabIdx == 1) {
			// DRONE HERO + 6 STATS
			drawDroneHero(g, px + pw * 0.5, top + 148, heroKind);
			var cols = 3;
			var cw = (pw - 68) / 3.0; // gap: 26px 34px
			var sy = py + ph - 216;
			var barColors = [COL_ORANGE, COL_PINK, COL_WHITE, COL_TEAL, COL_TEAL, COL_TEAL];
			for (i in 0...6) {
				var col = i % cols;
				var row = Std.int(i / cols);
				var cx = px + col * (cw + 34);
				var cy = sy + row * 88;
				var lbl = droneStats[i][0];
				var val = droneStats[i][1];
				if (val == "" || val == "—") continue;
				g.beginFill(barColors[i], 1.0);
				g.drawRect(cx, cy + 4, 4, 58);
				g.endFill();
				fmt(tfStatSmall[i], fHeadMed, 20, COL_WHITE, TextFormatAlign.LEFT, 0.62);
				tfStatSmall[i].visible = true; tfStatSmall[i].text = lbl;
				tfStatSmall[i].x = cx + 16; tfStatSmall[i].y = cy; tfStatSmall[i].width = cw - 16; tfStatSmall[i].height = tfStatSmall[i].textHeight + 8;

				tfStatBig[i].visible = true; tfStatBig[i].text = up(val);
				tfStatBig[i].x = cx + 16; tfStatBig[i].y = cy + 25; tfStatBig[i].width = cw - 16;
				fitText(tfStatBig[i], fHeadSemi, 32, 20, COL_WHITE, TextFormatAlign.LEFT);
				tfStatBig[i].height = tfStatBig[i].textHeight + 10;
			}
		} else if (tabIdx == 2) {
			// OSD LIVE PREVIEW
			fmt(tfRightTitle, fHeadBold, 44, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true; tfRightTitle.text = up(osdLabel);
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw; tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRightSub, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.visible = true; tfRightSub.text = "LIVE PREVIEW · " + up(videoSummary);
			tfRightSub.x = px; tfRightSub.y = top + 50; tfRightSub.width = pw; tfRightSub.height = tfRightSub.textHeight + 10;

			var frameX = px; var oy = top + 106; var frameW = pw; var oh = pw * 9.0 / 16.0;
			var ow = isWide ? frameW : (oh * 4.0 / 3.0);
			var ox = isWide ? frameX : (frameX + (frameW - ow) * 0.5);
			if (!isWide) {
				g.beginFill(0x07060A, 0.92);
				g.drawRoundRect(frameX, oy, frameW, oh, 12, 12);
				g.endFill();
			}
			gradFill(g, 0x8FC3E8, 0xF2C6A8, 1.0, 1.0, ox, oy, ow, oh * 0.49, Math.PI * 0.5);
			roundRectComplex(g, ox, oy, ow, oh * 0.49, isWide ? 12 : 0, isWide ? 12 : 0, 0, 0);
			g.endFill();
			gradFill(g, 0x6B6F7A, 0x3D3F46, 1.0, 1.0, ox, oy + oh * 0.49, ow, oh * 0.51, Math.PI * 0.5);
			roundRectComplex(g, ox, oy + oh * 0.49, ow, oh * 0.51, 0, 0, isWide ? 12 : 0, isWide ? 12 : 0);
			g.endFill();
			// Subtle analog scanlines if Analog
			if (safeStr(videoSummary).toLowerCase().indexOf("analog") >= 0) {
				var scanY = oy + 6.0;
				while (scanY < oy + oh - 4.0) {
					g.beginFill(0x000000, 0.12);
					g.drawRect(ox, scanY, ow, 2);
					g.endFill();
					scanY += 6.0;
				}
			}
			g.lineStyle(1, COL_WHITE, 0.14);
			g.drawRoundRect(frameX, oy, frameW, oh, 12, 12);
			g.lineStyle();

			if (osdMode != 4) {
				var setPrev = function(i:Int, txt:String, x:Float, y:Float, w:Float, sz:Int, align:TextFormatAlign, col:Int = 0xFFFFFF) {
					if (i >= tfPreview.length) return;
					var tf = tfPreview[i];
					tf.visible = true;
					tf.text = txt;
					fmt(tf, fOsd, sz, col, align);
					tf.x = x; tf.y = y; tf.width = w; tf.height = tf.textHeight + 8;
				};
				if (osdMode == 0 || osdMode == 1) {
					// 1:1 DJI Avata 2 / O4 Goggles vector HUD scaled from 1920/1440 x 1080 space via DjiIcons
					var isO4 = osdMode == 1;
					var sc = oh / 1080.0;
					var refW = isWide ? 1920.0 : 1440.0;
					var hudOx = ox + (ow - refW * sc) * 0.5;
					var fs = function(s:Float):Int return Math.round(Math.max(8.0, s * sc));

					// #3 53-tick fine DJI gimbal pitch ladder (right-edge rail)
					if (osdLadder) {
						var sLeft = refW - 106.0; var sTop = 228.0; var sH = 610.0; var lcx = sLeft + 13.0;
						for (t in 0...53) {
							var ty = oy + (sTop + (t / 52.0) * sH) * sc;
							var tw = ((t % 10 == 2) ? 24.0 : (t % 5 == 2 ? 17.0 : 10.0)) * sc;
							var th = ((t % 10 == 2) ? 2.4 : 1.8) * sc;
							var alp = (t % 10 == 2) ? 1.0 : 0.82;
							g.beginFill(COL_WHITE, alp);
							g.drawRect(hudOx + lcx * sc - tw * 0.5, ty - th * 0.5, tw, th);
							g.endFill();
						}
						var pct = Math.max(0.04, Math.min(0.96, (75.0 - uptilt) / 160.0));
						var my = oy + (sTop + pct * sH) * sc;
						var dotCx = hudOx + (sLeft + 13.0) * sc;
						g.beginFill(COL_WHITE, 1.0);
						g.drawCircle(dotCx, my, Math.max(2.5, 9.0 * sc));
						g.endFill();
						setPrev(12, Math.round(uptilt) + "°", dotCx - 66, my - 10, 56, fs(29), TextFormatAlign.RIGHT);
					}

					// Home point + Top-right Storage & REC
					if (!isO4) {
						DjiIcons.draw(g, DjiIcons.HOME_ARROW, hudOx + 64 * sc, oy + 532 * sc, sc, COL_WHITE, 1.0, true);
						setPrev(0, "H", hudOx + 84 * sc, oy + 528 * sc, 40 * sc, fs(31), TextFormatAlign.LEFT);

						setPrev(1, "15min", hudOx + (refW - 248) * sc, oy + 54 * sc, 110 * sc, fs(27), TextFormatAlign.RIGHT);
						DjiIcons.draw(g, DjiIcons.SA_CAM, hudOx + (refW - 128) * sc, oy + 56 * sc, 0.09638 * sc, COL_WHITE, 1.0, true);
						DjiIcons.draw(g, DjiIcons.SA_TRI, hudOx + (refW - 128) * sc, oy + 56 * sc, 0.09638 * sc, COL_WHITE, 1.0, false);

						setPrev(2, "10min", hudOx + (refW - 248) * sc, oy + 90 * sc, 110 * sc, fs(27), TextFormatAlign.RIGHT);
						DjiIcons.draw(g, DjiIcons.SG_CAM, hudOx + (refW - 128) * sc, oy + 92 * sc, 0.09615 * sc, COL_WHITE, 1.0, true);
						DjiIcons.draw(g, DjiIcons.SG_GOG, hudOx + (refW - 128) * sc, oy + 92 * sc, 0.09615 * sc, COL_WHITE, 1.0, false);
					}
					g.beginFill(0xF31628, 1.0);
					g.drawCircle(hudOx + (refW - 184) * sc, oy + 150 * sc, Math.max(2.2, 7.0 * sc));
					g.endFill();
					setPrev(3, isO4 ? "02:13" : "00:22", hudOx + (refW - 176) * sc, oy + 134 * sc, 110 * sc, fs(27), TextFormatAlign.RIGHT);

					// Bottom-left Mode badge + telemetry
					if (!isO4) {
						var isAng = safeStr(modeLabel).toLowerCase().indexOf("angle") >= 0;
						DjiIcons.draw(g, isAng ? DjiIcons.MODE_N : DjiIcons.MODE_M, hudOx + 88 * sc, oy + 966 * sc, 1.21875 * sc, COL_WHITE, 0.92, true);
						setPrev(4, "4.3m/s", hudOx + 188 * sc, oy + 954 * sc, 120 * sc, fs(27), TextFormatAlign.RIGHT);
						setPrev(5, "H  75m", hudOx + 188 * sc, oy + 992 * sc, 126 * sc, fs(38), TextFormatAlign.RIGHT);
						setPrev(6, "19m/s", hudOx + 324 * sc, oy + 954 * sc, 130 * sc, fs(27), TextFormatAlign.RIGHT);
						setPrev(7, "D  29m", hudOx + 324 * sc, oy + 992 * sc, 132 * sc, fs(38), TextFormatAlign.RIGHT);
						DjiIcons.draw(g, DjiIcons.GROUND_ARROW, hudOx + 486 * sc, oy + 996 * sc, sc, COL_WHITE, 1.0, true);
						setPrev(8, "3.0m", hudOx + 514 * sc, oy + 992 * sc, 110 * sc, fs(38), TextFormatAlign.LEFT);
					} else {
						setPrev(4, "68 KM/H", hudOx + 88 * sc, oy + 954 * sc, 150 * sc, fs(27), TextFormatAlign.LEFT);
						setPrev(5, up(modeLabel), hudOx + 88 * sc, oy + 992 * sc, 160 * sc, fs(38), TextFormatAlign.LEFT);
						setPrev(6, "H 75m", hudOx + 245 * sc, oy + 992 * sc, 140 * sc, fs(38), TextFormatAlign.LEFT);
					}

					// Bottom-right cluster (Goggles, Bitrate, RC/HD signal bars, Battery, Vision, GNSS)
					var gogX = refW - 246.0;
					var bitX = isO4 ? gogX - 78.0 : gogX - 202.0;
					var sigX = bitX - 96.0;
					var mbps = safeStr(videoSummary).toLowerCase().indexOf("digital") >= 0 ? "50" : "24";

					DjiIcons.draw(g, DjiIcons.GOGGLES, hudOx + gogX * sc, oy + 990 * sc, 0.3118 * sc, COL_WHITE, 1.0, true);
					setPrev(9, "100%", hudOx + (refW - 188) * sc, oy + 986 * sc, 108 * sc, fs(34), TextFormatAlign.RIGHT);
					setPrev(10, mbps, hudOx + (bitX - 22) * sc, oy + 976 * sc, 64 * sc, fs(27), TextFormatAlign.CENTER);
					setPrev(11, "Mbps", hudOx + (bitX - 22) * sc, oy + 1002 * sc, 64 * sc, fs(16), TextFormatAlign.CENTER);

					setPrev(13, "RC", hudOx + (sigX - 6) * sc, oy + 976 * sc, 44 * sc, fs(18), TextFormatAlign.LEFT);
					setPrev(14, "HD", hudOx + (sigX - 6) * sc, oy + 1001 * sc, 44 * sc, fs(18), TextFormatAlign.LEFT);
					for (sb in DjiIcons.SIG_BARS) {
						DjiIcons.draw(g, sb, hudOx + (sigX + 30) * sc, oy + 983 * sc, sc, COL_WHITE, 1.0, true);
						DjiIcons.draw(g, sb, hudOx + (sigX + 30) * sc, oy + 1008 * sc, sc, COL_WHITE, 1.0, true);
					}

					if (isO4) {
						DjiIcons.draw(g, DjiIcons.O4_CRAFT, hudOx + (sigX - 152) * sc, oy + 992 * sc, sc, COL_WHITE, 1.0, true);
						setPrev(15, "24.7V", hudOx + (sigX - 132) * sc, oy + 986 * sc, 114 * sc, fs(36), TextFormatAlign.RIGHT);
					} else {
						DjiIcons.draw(g, DjiIcons.ANT_DISH, hudOx + (gogX - 84) * sc, oy + 986 * sc, 0.488 * sc, COL_WHITE, 1.0, true);
						DjiIcons.draw(g, DjiIcons.ANT_ARCS, hudOx + (gogX - 84) * sc, oy + 986 * sc, 0.488 * sc, COL_WHITE, 1.0, true);
						DjiIcons.draw(g, DjiIcons.VISION, hudOx + (gogX - 160) * sc, oy + 986 * sc, 1.173 * sc, COL_WHITE, 1.0, true);
						setPrev(15, "15'20\"", hudOx + (sigX - 154) * sc, oy + 986 * sc, 132 * sc, fs(37), TextFormatAlign.RIGHT);
						DjiIcons.draw(g, DjiIcons.BAT_INNER, hudOx + (sigX - 244) * sc, oy + 984 * sc, 0.828 * sc, 0xA1A1A1, 0.88, false);
						DjiIcons.draw(g, DjiIcons.BAT_FRAME, hudOx + (sigX - 244) * sc, oy + 984 * sc, 0.828 * sc, COL_WHITE, 1.0, true);
						setPrev(16, "96", hudOx + (sigX - 242) * sc, oy + 989 * sc, 72 * sc, fs(24), TextFormatAlign.CENTER);
					}
				} else {
					setPrev(2, osdMode == 2 ? "-+-" : "", ox + ow * 0.5 - 60, oy + oh * 0.47, 120, 24, TextFormatAlign.CENTER);
					setPrev(3, osdMode == 2 ? "68 KM/H" : "68 km/h", ox + 22, oy + oh * 0.44, 150, 21, TextFormatAlign.LEFT);
					setPrev(4, osdMode == 2 ? "12 M" : "12 m", ox + ow - 172, oy + oh * 0.44, 150, 21, TextFormatAlign.RIGHT);
					setPrev(5, "4.12V", ox + 22, oy + oh - 44, 140, 22, TextFormatAlign.LEFT);
					setPrev(6, osdMode == 2 ? "ACRO" : "", ox + ow * 0.5 - 60, oy + oh - 44, 120, 21, TextFormatAlign.CENTER);
					setPrev(7, osdMode == 2 ? "01:42" : "", ox + ow - 140, oy + oh - 44, 120, 22, TextFormatAlign.RIGHT);
				}

				if (stickOverlay) {
					var sb = 46.0;
					var gapS = 14.0;
					var sy = oy + oh - sb - 14.0;
					var sxL = ox + ow * 0.5 - sb - gapS * 0.5;
					var sxR = ox + ow * 0.5 + gapS * 0.5;
					for (k in 0...2) {
						var bx = k == 0 ? sxL : sxR;
						g.beginFill(0x16121C, 0.72);
						g.lineStyle(1.4, k == 0 ? COL_PINK : COL_ORANGE, 0.85);
						g.drawRoundRect(bx, sy, sb, sb, 6, 6);
						g.endFill();
						g.lineStyle(1, COL_WHITE, 0.16);
						g.moveTo(bx + sb * 0.5, sy + 4); g.lineTo(bx + sb * 0.5, sy + sb - 4);
						g.moveTo(bx + 4, sy + sb * 0.5); g.lineTo(bx + sb - 4, sy + sb * 0.5);
						g.lineStyle();
						g.beginFill(COL_WHITE, 1.0);
						g.drawCircle(bx + sb * 0.5, sy + sb * (k == 0 ? 0.62 : 0.5), 4.5);
						g.endFill();
					}
				}
				if (crosshairOn) {
					var chCx = ox + ow * 0.5;
					var chCy = oy + oh * 0.5;
					var chGap = 4.0;
					var chArm = 10.0;
					g.lineStyle(2.4, 0x000000, 0.65);
					g.moveTo(chCx - chArm, chCy); g.lineTo(chCx - chGap, chCy);
					g.moveTo(chCx + chGap, chCy); g.lineTo(chCx + chArm, chCy);
					g.moveTo(chCx, chCy - chArm); g.lineTo(chCx, chCy - chGap);
					g.moveTo(chCx, chCy + chGap); g.lineTo(chCx, chCy + chArm);
					g.lineStyle(1.4, COL_WHITE, 0.94);
					g.moveTo(chCx - chArm, chCy); g.lineTo(chCx - chGap, chCy);
					g.moveTo(chCx + chGap, chCy); g.lineTo(chCx + chArm, chCy);
					g.moveTo(chCx, chCy - chArm); g.lineTo(chCx, chCy - chGap);
					g.moveTo(chCx, chCy + chGap); g.lineTo(chCx, chCy + chArm);
					g.lineStyle();
					g.beginFill(0x000000, 0.72);
					g.drawCircle(chCx, chCy, 2.0);
					g.endFill();
					g.beginFill(COL_WHITE, 0.96);
					g.drawCircle(chCx, chCy, 1.2);
					g.endFill();
				}
				if (osdRadarMode == 0 || osdRadarMode == 2) {
					var rw = Math.min(ow * 0.56, 220.0);
					var rx = ox + (ow - rw) * 0.5;
					var ry = oy + 10.0;
					g.beginFill(0x120E18, 0.72);
					g.lineStyle(1, COL_WHITE, 0.20);
					g.drawRoundRect(rx, ry, rw, 18.0, 5, 5);
					g.endFill();
					g.lineStyle();
					g.beginFill(COL_CYAN, 1.0);
					g.moveTo(rx + rw * 0.62, ry + 12.0);
					g.lineTo(rx + rw * 0.62 - 4.0, ry + 18.0);
					g.lineTo(rx + rw * 0.62 + 4.0, ry + 18.0);
					g.endFill();
					setPrev(17, "N", ox + ow * 0.5 - 24, ry + 1.0, 48, 12, TextFormatAlign.CENTER, COL_CYAN);
					setPrev(18, "H 75m", rx + rw * 0.62 - 36, ry + 19.0, 72, 11, TextFormatAlign.CENTER, COL_CYAN);
				}
				if (osdRadarMode == 1 || osdRadarMode == 2) {
					var mmW = 72.0;
					var mmH = 42.0;
					var mmX = ox + 14.0;
					var mmY = oy + oh - mmH - 36.0;
					g.beginFill(0x10131C, 0.84);
					g.lineStyle(1.2, 0x38D9F5, 0.55);
					g.drawRoundRect(mmX, mmY, mmW, mmH, 4, 4);
					g.endFill();
					// GPS gradient route preview inside native GTA minimap box
					g.lineStyle(2.0, 0x38D9F5, 0.90);
					g.moveTo(mmX + 12.0, mmY + mmH - 8.0);
					g.curveTo(mmX + mmW * 0.55, mmY + mmH * 0.62, mmX + mmW - 14.0, mmY + 10.0);
					g.lineStyle();
					g.beginFill(COL_WHITE, 0.95);
					g.drawCircle(mmX + 12.0, mmY + mmH - 8.0, 2.2);
					g.endFill();
				}
				if (osdMarker) {
					var pxM = ox + ow * 0.28;
					var pyM = oy + oh * 0.56;
					g.lineStyle(1.4, COL_CYAN, 0.95);
					g.moveTo(pxM, pyM - 6); g.lineTo(pxM + 6, pyM); g.lineTo(pxM, pyM + 6); g.lineTo(pxM - 6, pyM); g.lineTo(pxM, pyM - 6);
					g.lineStyle();
					g.beginFill(COL_CYAN, 0.95);
					g.drawCircle(pxM, pyM, 1.8);
					g.endFill();
					setPrev(19, "PILOT 42m", pxM - 48, pyM - 22, 96, 11, TextFormatAlign.CENTER, COL_CYAN);
				}
				if (osdTricks) {
					var tbX = ox + 14.0;
					var tbY = oy + 10.0;
					g.beginFill(0x18101C, 0.74);
					g.lineStyle(1, COL_PINK, 0.80);
					g.drawRoundRect(tbX, tbY, 108.0, 20.0, 5, 5);
					g.endFill();
					g.lineStyle();
					setPrev(20, "SPLIT-S · 3×", tbX, tbY + 2.0, 108.0, 11, TextFormatAlign.CENTER, COL_WHITE);
				}
			}
		} else if (tabIdx == 3) {
			// CAMERA: SIDE VIEW UPTILT & FOV CONE
			fmt(tfRightTitle, fHeadBold, 44, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true; tfRightTitle.text = "CAMERA";
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw; tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRightSub, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.visible = true; tfRightSub.text = "SIDE VIEW: UPTILT AND FIELD OF VIEW";
			tfRightSub.x = px; tfRightSub.y = top + 50; tfRightSub.width = pw; tfRightSub.height = tfRightSub.textHeight + 10;

			var gx = px; var gy = top + 106; var gw = pw; var gh = 356.0;
			g.beginFill(0x000000, 0.20);
			g.drawRoundRect(gx, gy, gw, gh, 12, 12);
			g.endFill();

			var cx = gx + 148; var cy = gy + gh * 0.58;
			var t = animTilt * Math.PI / 180.0;
			var half = Math.min(82.0, animFov * 0.5) * Math.PI / 180.0;
			var a1 = -t - half;
			var a2 = -t + half;
			var maxL = 300.0;

			var bx0 = gx + 10; var by0 = gy + 10;
			var bx1 = gx + gw - 10; var by1 = gy + gh - 10;
			var clipRay = function(ang:Float):Array<Float> {
				var dx = Math.cos(ang);
				var dy = Math.sin(ang);
				var d = maxL;
				if (dx > 0.001) d = Math.min(d, (bx1 - cx) / dx);
				else if (dx < -0.001) d = Math.min(d, (bx0 - cx) / dx);
				if (dy > 0.001) d = Math.min(d, (by1 - cy) / dy);
				else if (dy < -0.001) d = Math.min(d, (by0 - cy) / dy);
				if (d < 0) d = 0;
				return [cx + dx * d, cy + dy * d];
			};

			g.lineStyle(1.5, COL_WHITE, 0.20);
			g.moveTo(gx + 16, cy); g.lineTo(gx + gw - 16, cy);
			g.lineStyle();

			gradFill(g, COL_PINK, COL_ORANGE, 0.55, 0.0, cx, gy + 20, maxL, gh - 40);
			g.moveTo(cx, cy);
			var arcSteps = 24;
			for (k in 0...arcSteps + 1) {
				var ang = a1 + (a2 - a1) * (k / arcSteps);
				var pt = clipRay(ang);
				g.lineTo(pt[0], pt[1]);
			}
			g.lineTo(cx, cy);
			g.endFill();

			g.lineStyle(2.5, COL_WHITE, 0.90);
			var axPt = clipRay(-t);
			var axDx = axPt[0] - cx; var axDy = axPt[1] - cy;
			var axLen = Math.sqrt(axDx * axDx + axDy * axDy);
			var drawLen = Math.min(axLen, 210.0);
			g.moveTo(cx, cy);
			g.lineTo(cx + Math.cos(-t) * drawLen, cy + Math.sin(-t) * drawLen);
			g.lineStyle();

			// Side profile quad
			g.beginFill(0x1D1D24, 1.0);
			g.lineStyle(2.5, COL_TEAL, 1.0);
			g.drawRoundRect(cx - 64, cy - 10, 128, 20, 8, 8);
			g.endFill();
			g.lineStyle();
			g.beginFill(COL_TEAL, 0.50);
			g.drawEllipse(cx - 88, cy - 22, 66, 10);
			g.drawEllipse(cx + 22, cy - 22, 66, 10);
			g.endFill();
			g.beginFill(COL_PINK, 1.0);
			g.drawCircle(cx, cy, 7);
			g.endFill();

			fmt(tfCamAngle, fHeadSemi, 38, COL_WHITE, TextFormatAlign.RIGHT);
			tfCamAngle.visible = true; tfCamAngle.text = Math.round(uptilt) + (uptilt < 0 ? "° TILT" : "° UPTILT");
			tfCamAngle.x = gx + gw - 245; tfCamAngle.y = gy + gh - 96; tfCamAngle.width = 220; tfCamAngle.height = tfCamAngle.textHeight + 8;

			fmt(tfCamFov, fHeadMed, 30, COL_WHITE, TextFormatAlign.RIGHT, 0.65);
			tfCamFov.visible = true; tfCamFov.text = "FOV " + Math.round(fov) + "° / " + (isWide ? "16:9" : "4:3");
			tfCamFov.x = gx + gw - 245; tfCamFov.y = gy + gh - 50; tfCamFov.width = 220; tfCamFov.height = tfCamFov.textHeight + 8;
		} else {
			drawRadioRightPane(g, px, py, top, pw);
		}
	}

	function drawRadioRightPane(g:Graphics, px:Float, py:Float, top:Float, pw:Float) {
		// Top radio header shared across Calibrate / Control / Advanced (Rates shows formula header)
		if (radSub == 0) {
			// SUBMENU 0: LIFTOFF GUIDED CALIBRATION + BORDERLESS FULL-BLEED 2.5D CONTROLLER
			fmt(tfRightTitle, fHeadBold, 42, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true;
			tfRightTitle.text = up(radioConn ? "   " + radioName : "   NO CONTROLLER DETECTED");
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw - 190;
			fitText(tfRightTitle, fHeadBold, 42, 24, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;
			g.beginFill(radioConn ? COL_GREEN : COL_RED, 1.0);
			g.drawCircle(px + 9, top + 24, 6);
			g.endFill();

			fmt(tfRadMeta[0], fHeadSemi, 20, COL_CYAN, TextFormatAlign.RIGHT, 0.95);
			tfRadMeta[0].visible = true;
			tfRadMeta[0].text = "MODE " + radStickMode + " · DZ " + radDzPct + "%";
			tfRadMeta[0].x = px + pw - 190; tfRadMeta[0].y = top + 12; tfRadMeta[0].width = 190; tfRadMeta[0].height = tfRadMeta[0].textHeight + 8;

			fmt(tfRightSub, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.68);
			tfRightSub.visible = true;
			tfRightSub.text = up(radioConn ? radCalHint : "PLUG IN A DJI RC3 OR USB CONTROLLER TO BEGIN CALIBRATION");
			tfRightSub.x = px; tfRightSub.y = top + 48; tfRightSub.width = pw; tfRightSub.height = tfRightSub.textHeight + 8;

			// Borderless full-bleed controller viewport below header (strictly clipped above center_alert)
			var vx = px - 14; var vy = top + 88; var vw = pw + 28; var vh = radCalAlert ? 394.0 : 454.0;
			var useRawSticks = (radCalStage >= 1 && radCalStage <= 10) && radRawCnt >= 4;
			var cLX = useRawSticks ? radUbarVal[0] : (radStickMode <= 2 ? animYaw : animRoll);
			var cLY = useRawSticks ? radUbarVal[1] : ((radStickMode == 2 || radStickMode == 3) ? animThr : animPitch);
			var cRX = useRawSticks ? radUbarVal[2] : (radStickMode <= 2 ? animRoll : animYaw);
			var cRY = useRawSticks ? radUbarVal[3] : ((radStickMode == 1 || radStickMode == 4) ? animThr : animPitch);
			ctrlView.visible = true;
			ctrlView.setViewport(vx, vy, vw, vh);
			ctrlView.updateState(radCalCam, radCalGlow, radCalStage, radCalPct, cLX, cLY, cRX, cRY, rcBtns, radGimbalInfo[4], radioConn, radCalTitle, radCalHint, radCalPilotLive);

			if (radCalAlert) {
				var ay = vy + vh + 8.0;
				g.beginFill(0x3B2308, 0.92);
				g.lineStyle(1.5, COL_AMBER, 0.90);
				g.drawRoundRect(px, ay, pw, 40, 8, 8);
				g.endFill();
				g.lineStyle();
				tfRadAlert.visible = true;
				tfRadAlert.text = "PROBLEMS CENTERING STICKS? PICK USE CURRENT CENTER OR INCREASE DEADZONE";
				fitText(tfRadAlert, fHeadSemi, 18, 13, 0xFFF3D6, TextFormatAlign.CENTER);
				tfRadAlert.x = px + 10; tfRadAlert.width = pw - 20;
				centerTf(tfRadAlert, ay, 40);
			}
		} else if (radSub == 1) {
			// SUBMENU 1: LIVE BETAFLIGHT MULTI-AXIS RATES & CURVE
			var rTypes = ["BETAFLIGHT", "RACEFLIGHT", "KISS", "ACTUAL", "QUICK"];
			var rtName = rTypes[Std.int(Math.max(0, Math.min(4, radRatesType)))];
			var axNames = ["ROLL", "PITCH", "YAW"];
			var axCols = [COL_PINK, COL_ORANGE, COL_CYAN];
			var curAx = Std.int(Math.max(0, Math.min(2, radRateAxis)));

			fmt(tfRightTitle, fHeadBold, 42, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true;
			tfRightTitle.text = rtName + " RATES";
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw - 180;
			tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRadMeta[0], fHeadSemi, 20, axCols[curAx], TextFormatAlign.RIGHT);
			tfRadMeta[0].visible = true;
			tfRadMeta[0].text = "EDITING: " + axNames[curAx];
			tfRadMeta[0].x = px + pw - 180; tfRadMeta[0].y = top + 12; tfRadMeta[0].width = 180; tfRadMeta[0].height = tfRadMeta[0].textHeight + 6;

			fmt(tfRightSub, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.65);
			tfRightSub.visible = true;
			tfRightSub.text = radRatesValid ? "LIVE BETAFLIGHT TUNING SYNCED" : "PRESET PREVIEW (SPAWN QUAD TO EDIT LIVE)";
			tfRightSub.x = px; tfRightSub.y = top + 48; tfRightSub.width = pw; tfRightSub.height = tfRightSub.textHeight + 8;

			var gx = px; var gy = top + 86; var gw = pw; var gh = 330.0;
			g.beginFill(0x000000, 0.24);
			g.lineStyle(1, COL_WHITE, 0.14);
			g.drawRoundRect(gx, gy, gw, gh, 12, 12);
			g.endFill();

			// Chart grid & axes
			var cx = gx + gw * 0.5;
			var cy = gy + gh * 0.5;
			g.lineStyle(1, COL_WHITE, 0.14);
			g.moveTo(gx + 14, cy); g.lineTo(gx + gw - 14, cy);
			g.moveTo(cx, gy + 14); g.lineTo(cx, gy + gh - 14);
			g.moveTo(gx + 14, cy - gh * 0.23); g.lineTo(gx + gw - 14, cy - gh * 0.23);
			g.moveTo(gx + 14, cy + gh * 0.23); g.lineTo(gx + gw - 14, cy + gh * 0.23);

			var peakDps = Math.max(400.0, Math.max(radMaxDps[0], Math.max(radMaxDps[1], radMaxDps[2])) * 1.06);
			// Plot all 3 axes (inactive subtle, active bright)
			for (pass in 0...2) {
				for (a in 0...3) {
					var isAct = a == curAx;
					if ((pass == 0 && isAct) || (pass == 1 && !isAct)) continue;
					g.lineStyle(isAct ? 3.2 : 1.6, axCols[a], isAct ? 1.0 : 0.45);
					var steps = 64;
					for (s in 0...steps + 1) {
						var rx = -1.0 + (2.0 * s / steps);
						var dps = evalBfRate(radRatesType, radRcRate[a], radSrate[a], radExpo[a], rx);
						var sx = gx + 16 + (rx + 1.0) * 0.5 * (gw - 32);
						var sy = cy - (dps / peakDps) * (gh * 0.46);
						if (s == 0) g.moveTo(sx, sy); else g.lineTo(sx, sy);
					}
				}
			}
			g.lineStyle();

			// Live moving stick marker on the selected axis curve
			var stickVal = curAx == 0 ? animRoll : (curAx == 1 ? animPitch : animYaw);
			var curDps = evalBfRate(radRatesType, radRcRate[curAx], radSrate[curAx], radExpo[curAx], stickVal);
			var dotX = gx + 16 + (stickVal + 1.0) * 0.5 * (gw - 32);
			var dotY = cy - (curDps / peakDps) * (gh * 0.46);
			g.beginFill(axCols[curAx], 0.28);
			g.drawCircle(dotX, dotY, 16);
			g.endFill();
			g.beginFill(COL_WHITE, 1.0);
			g.drawCircle(dotX, dotY, 7);
			g.endFill();

			fmt(tfCurveMax, fHeadSemi, 22, COL_WHITE, TextFormatAlign.LEFT);
			tfCurveMax.visible = true;
			tfCurveMax.text = axNames[curAx] + " MAX " + Math.round(radMaxDps[curAx]) + "°/S · LIVE " + Math.round(curDps) + "°/S";
			tfCurveMax.x = gx + 18; tfCurveMax.y = gy + 14; tfCurveMax.width = 400; tfCurveMax.height = tfCurveMax.textHeight + 8;

			// 4-column summary cards below chart (Roll / Pitch / Yaw / Throttle)
			var cardY = gy + gh + 16.0;
			var cardW = (pw - 24.0) * 0.25;
			for (i in 0...4) {
				var kx = px + i * (cardW + 8.0);
				var selCard = i < 3 && i == curAx;
				g.beginFill(0x000000, selCard ? 0.34 : 0.20);
				g.lineStyle(1.2, i < 3 ? axCols[i] : COL_TEAL, selCard ? 0.85 : 0.25);
				g.drawRoundRect(kx, cardY, cardW, 92, 10, 10);
				g.endFill();
				g.lineStyle();

				fmt(tfRadMeta[i + 1], fHeadSemi, 18, i < 3 ? axCols[i] : COL_TEAL, TextFormatAlign.LEFT);
				tfRadMeta[i + 1].visible = true;
				tfRadMeta[i + 1].text = i < 3 ? (axNames[i] + " " + Math.round(radMaxDps[i]) + "°") : "THROTTLE";
				tfRadMeta[i + 1].x = kx + 12; tfRadMeta[i + 1].y = cardY + 10; tfRadMeta[i + 1].width = cardW - 24; tfRadMeta[i + 1].height = tfRadMeta[i + 1].textHeight + 6;

				fmt(tfRadRaw[i], fHeadMed, 17, COL_WHITE, TextFormatAlign.LEFT, 0.82);
				tfRadRaw[i].visible = true;
				tfRadRaw[i].text = i < 3
					? ("RC " + Std.int(radRcRate[i]) + " · SR " + Std.int(radSrate[i]) + "\nEXPO " + Std.int(radExpo[i]) + "%")
					: ("MID " + Std.int(radThrMid) + "%\nEXPO " + Std.int(radThrExpo) + "%");
				tfRadRaw[i].wordWrap = true;
				tfRadRaw[i].multiline = true;
				tfRadRaw[i].x = kx + 12; tfRadRaw[i].y = cardY + 38; tfRadRaw[i].width = cardW - 24; tfRadRaw[i].height = 46;
			}
		} else if (radSub == 2) {
			// SUBMENU 2: CONTROL (CONTROLLER BINDINGS + COMPACT 3D BOXER)
			fmt(tfRightTitle, fHeadBold, 40, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true;
			tfRightTitle.text = up(radioConn ? "   CONTROLLER BINDINGS" : "   NO CONTROLLER DETECTED");
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw;
			tfRightTitle.height = tfRightTitle.textHeight + 10;
			g.beginFill(radioConn ? COL_GREEN : COL_RED, 1.0);
			g.drawCircle(px + 9, top + 24, 6);
			g.endFill();

			fmt(tfRightSub, fHeadMed, 20, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.visible = true;
			tfRightSub.text = radioConn ? (up(radioName) + " LIVE") : "NO CONTROLLER DETECTED · CLICK ANY CONTROL ON LEFT";
			tfRightSub.x = px; tfRightSub.y = top + 48; tfRightSub.width = pw; tfRightSub.height = tfRightSub.textHeight + 8;

			var vx = px; var vy = top + 76; var vw = pw; var vh = 196.0;
			ctrlView.visible = true;
			ctrlView.setViewport(vx, vy, vw, vh);
			ctrlView.updateState(6, 0, 0, 0, animYaw, animThr, animRoll, animPitch, rcBtns, radGimbalInfo[4], radioConn, "CONTROL", "CHANNELS LIVE", true);

			var chNames = ["THROTTLE", "YAW", "PITCH", "ROLL"];
			var chVals = [animThr, animYaw, animPitch, animRoll];
			var by = vy + vh + 12.0;
			for (i in 0...4) {
				var frac = Math.max(0.0, Math.min(1.0, (chVals[i] + 1.0) * 0.5));
				fmt(tfRadioBarsLbl[i], fHeadMed, 19, COL_WHITE, TextFormatAlign.LEFT, 0.72);
				tfRadioBarsLbl[i].visible = true; tfRadioBarsLbl[i].text = chNames[i];
				tfRadioBarsLbl[i].x = px; tfRadioBarsLbl[i].y = by; tfRadioBarsLbl[i].width = 148; tfRadioBarsLbl[i].height = tfRadioBarsLbl[i].textHeight + 6;

				var bx = px + 156; var bw = pw - 156 - 76;
				g.beginFill(COL_WHITE, 0.14);
				g.drawRoundRect(bx, by + 8, bw, 10, 5, 5);
				g.endFill();
				if (frac > 0.01) {
					gradFill(g, COL_CYAN, COL_PINK, 1.0, 1.0, bx, by + 8, bw * frac, 10);
					g.drawRoundRect(bx, by + 8, bw * frac, 10, 5, 5);
					g.endFill();
				}
				g.beginFill(COL_WHITE, 1.0);
				g.drawCircle(bx + bw * frac, by + 13, 5.5);
				g.endFill();

				fmt(tfRadioBarsVal[i], fHeadSemi, 20, COL_WHITE, TextFormatAlign.RIGHT);
				tfRadioBarsVal[i].visible = true; tfRadioBarsVal[i].text = Std.string(Math.round(1000 + frac * 1000));
				tfRadioBarsVal[i].x = px + pw - 68; tfRadioBarsVal[i].y = by; tfRadioBarsVal[i].width = 68; tfRadioBarsVal[i].height = tfRadioBarsVal[i].textHeight + 6;
				by += 27;
			}

			var bnames = ["B1", "B2", "B3", "B4", "B5", "B6", "B7", "B8"];
			var bpx = px;
			var bpy = by + 6.0;
			var bh = 30.0;
			for (i in 0...8) {
				var pressed = (rcBtns & (1 << i)) != 0;
				tfRcBtns[i].visible = true; tfRcBtns[i].text = bnames[i];
				fmt(tfRcBtns[i], fHeadSemi, 17, pressed ? 0x10201E : COL_WHITE, TextFormatAlign.CENTER, pressed ? 1.0 : 0.65);
				var bw = Math.max(46.0, tfRcBtns[i].textWidth + 24.0);
				g.beginFill(pressed ? COL_TEAL : COL_WHITE, pressed ? 1.0 : 0.10);
				g.drawRoundRect(bpx, bpy, bw, bh, 5, 5);
				g.endFill();
				tfRcBtns[i].x = bpx; tfRcBtns[i].width = bw;
				centerTf(tfRcBtns[i], bpy, bh);
				bpx += bw + 7;
			}

			// 6 role cards (plain-English labels, no AUX1..6 prefix)
			var auxRole = ["ARM", "MODE", "BEEP", "TURTLE", "AIR", "OSD"];
			var ay0 = bpy + bh + 12.0;
			var aw = (pw - 16.0) / 3.0;
			var ah = 40.0;
			for (i in 0...6) {
				var colIdx = i % 3;
				var rowIdx = Std.int(i / 3);
				var ax = px + colIdx * (aw + 8.0);
				var ay = ay0 + rowIdx * (ah + 8.0);
				var bTag = safeStr(radAuxBind[i]);
				var waiting = bTag == "WAIT";
				var active = radAuxLive[i] > 0.25;
				g.beginFill(waiting ? 0x3B2308 : (active ? 0x133834 : 0x000000), waiting || active ? 0.90 : 0.24);
				g.lineStyle(1, waiting ? COL_AMBER : (active ? COL_TEAL : COL_WHITE), waiting || active ? 0.85 : 0.15);
				g.drawRoundRect(ax, ay, aw, ah, 7, 7);
				g.endFill();
				g.lineStyle();
				tfRadAux[i].visible = true;
				var auxMode = i < radAuxTgl.length ? radAuxTgl[i] : 0;
				var modeTag = auxMode == 2 ? "HOLD" : (auxMode == 1 ? "TGL" : "SW");
				tfRadAux[i].text = auxRole[i] + "  ·  " + (waiting ? "WAIT..." : (bTag == "-" ? "NONE" : (bTag + " " + modeTag)));
				fitText(tfRadAux[i], fHeadSemi, 17, 13, active ? COL_TEAL : (waiting ? COL_AMBER : COL_WHITE), TextFormatAlign.LEFT, active || waiting ? 1.0 : 0.80);
				tfRadAux[i].x = ax + 10; tfRadAux[i].width = aw - 20;
				centerTf(tfRadAux[i], ay, ah);
			}
		} else {
			// SUBMENU 3: ADVANCED RAW HID & DIAGNOSTICS
			fmt(tfRightTitle, fHeadBold, 42, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true;
			tfRightTitle.text = up(radioConn ? "   RAW HID DIAGNOSTICS" : "   NO RADIO");
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw;
			tfRightTitle.height = tfRightTitle.textHeight + 10;
			g.beginFill(radioConn ? COL_GREEN : COL_RED, 1.0);
			g.drawCircle(px + 9, top + 26, 6);
			g.endFill();

			fmt(tfRightSub, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.65);
			tfRightSub.visible = true;
			tfRightSub.text = radioConn
				? (up(radioName) + " · " + radRawCnt + " AXES · " + radBtnCnt + " BTNS · DZ " + radDzPct + "%")
				: "PLUG IN DJI RC3 OR EDGETX RADIO OVER USB";
			tfRightSub.x = px; tfRightSub.y = top + 48; tfRightSub.width = pw; tfRightSub.height = tfRightSub.textHeight + 8;

			var ay = top + 88.0;
			var roleName = function(ax:Int):String {
				if (radStickAxes[0] == ax) return "ROLL";
				if (radStickAxes[1] == ax) return "PITCH";
				if (radStickAxes[2] == ax) return "THR";
				if (radStickAxes[3] == ax) return "YAW";
				if (radGimbalInfo[0] == ax) return "GIMBAL";
				return "RAW";
			};
			for (i in 0...8) {
				var v = i < radRawCnt ? radRawAxes[i] : 0.0;
				var role = roleName(i);
				var activeAx = i < radRawCnt;
				var driftWarn = activeAx && (role == "ROLL" || role == "PITCH" || role == "YAW") && Math.abs(v) > 0.08;
				var bx = px + 148; var bw = pw - 148 - 76;
				g.beginFill(COL_WHITE, activeAx ? 0.14 : 0.05);
				g.drawRoundRect(bx, ay + 10, bw, 10, 5, 5);
				g.endFill();
				g.beginFill(COL_WHITE, 0.25);
				g.drawRect(bx + bw * 0.5 - 0.5, ay + 6, 1, 18);
				g.endFill();
				if (activeAx) {
					var norm = Math.max(-1.0, Math.min(1.0, v));
					var px0 = bx + bw * 0.5;
					var px1 = px0 + norm * (bw * 0.5);
					g.beginFill(driftWarn ? COL_AMBER : (role != "RAW" ? COL_CYAN : COL_PINK), 0.90);
					g.drawRoundRect(Math.min(px0, px1), ay + 10, Math.max(3.0, Math.abs(px1 - px0)), 10, 4, 4);
					g.endFill();
				}
				tfRadRaw[i].visible = true;
				tfRadRaw[i].text = "AXIS " + (i + 1) + " · " + role;
				fmt(tfRadRaw[i], fHeadSemi, 18, driftWarn ? COL_AMBER : COL_WHITE, TextFormatAlign.LEFT, activeAx ? 0.92 : 0.35);
				tfRadRaw[i].x = px; tfRadRaw[i].y = ay; tfRadRaw[i].width = 142; tfRadRaw[i].height = tfRadRaw[i].textHeight + 6;

				fmt(tfRadMeta[i], fHeadSemi, 18, driftWarn ? COL_AMBER : COL_WHITE, TextFormatAlign.RIGHT, activeAx ? 0.95 : 0.35);
				tfRadMeta[i].visible = true;
				tfRadMeta[i].text = activeAx ? (Math.round(v * 100) / 100.0 + (driftWarn ? " !" : "")) : "--";
				tfRadMeta[i].x = px + pw - 70; tfRadMeta[i].y = ay; tfRadMeta[i].width = 70; tfRadMeta[i].height = tfRadMeta[i].textHeight + 6;
				ay += 36.0;
			}

			fmt(tfRightNote, fHeadMed, 20, radStatusMsg != "" ? COL_TEAL : COL_WHITE, TextFormatAlign.LEFT, 0.78);
			tfRightNote.visible = true;
			var gTxt = radGimbalInfo[0] >= 0 ? ("AXIS " + (radGimbalInfo[0] + 1) + (radGimbalInfo[2] == 1 ? " SLIDER" : " SCROLL")) : "UNBOUND";
			tfRightNote.text = "GIMBAL DIAL: " + gTxt + (radStatusMsg != "" ? ("   ·   CLI: " + up(radStatusMsg)) : "");
			tfRightNote.x = px; tfRightNote.y = ay + 16; tfRightNote.width = pw; tfRightNote.height = tfRightNote.textHeight + 8;
		}
	}

	function evalBfRate(rType:Int, rcR:Float, sR:Float, ex:Float, rcIn:Float):Float {
		var rc = rcIn;
		var a = Math.abs(rc);
		var out = 0.0;
		switch (rType) {
			case 0: // BETAFLIGHT
				if (ex > 0) {
					var e = ex / 100.0;
					rc = rc * (a * a * a) * e + rc * (1.0 - e);
				}
				var rr = rcR / 100.0;
				if (rr > 2.0) rr += 14.54 * (rr - 2.0);
				out = 200.0 * rr * rc;
				if (sR > 0) {
					var d = 1.0 - a * (sR / 100.0);
					if (d < 0.01) d = 0.01;
					out *= 1.0 / d;
				}
			case 1: // RACEFLIGHT
				rc = (1.0 + 0.01 * ex * (rc * rc - 1.0)) * rc;
				out = 10.0 * rcR * rc * (1.0 + a * sR * 0.01);
			case 2: // KISS
				var curve = ex / 100.0;
				var d = 1.0 - a * (sR / 100.0);
				if (d < 0.01) d = 0.01;
				var c = ((rc * rc * rc) * curve + rc * (1.0 - curve)) * (rcR / 1000.0);
				out = 2000.0 * (1.0 / d) * c;
			case 4: // QUICK
				var rr = rcR * 2.0;
				var maxD = Math.max(sR * 10.0, rr);
				var e = ex / 100.0;
				var sfc = (maxD / Math.max(1.0, rr) - 1.0) / Math.max(1.0, maxD / Math.max(1.0, rr));
				var curve = (a * a * a) * e + a * (1.0 - e);
				var d = 1.0 - curve * sfc;
				if (d < 0.01) d = 0.01;
				out = rc * rr * (1.0 / d);
			default: // ACTUAL (3)
				var e = ex / 100.0;
				var rc5 = rc * rc * rc * rc * rc;
				var ef = a * (rc5 * e + rc * (1.0 - e));
				var centre = rcR * 10.0;
				var move = Math.max(0.0, sR * 10.0 - centre);
				out = rc * centre + move * ef;
		}
		return Math.max(-1998.0, Math.min(1998.0, out));
	}

	function drawDroneHero(g:Graphics, cx:Float, baseCy:Float, kind:String) {
		var mPad = new Matrix();
		mPad.createGradientBox(460, 120, 0, cx - 230, baseCy + 56);
		g.beginGradientFill(GradientType.RADIAL, [COL_PINK, COL_GLASS], [0.45, 0.0], [0, 255], mPad);
		g.drawEllipse(cx - 230, baseCy + 56, 460, 120);
		g.endFill();

		if (heroImgUrl != "" && heroImgUrl != loadedHeroUrl) {
			loadedHeroUrl = heroImgUrl;
			try {
				heroLoader.load(new URLRequest(heroImgUrl));
			} catch (_:Dynamic) {}
		}
		if (loadedHeroUrl != "") {
			var idx = Std.int(heroPhase) % 24;
			heroLoader.x = -(idx % 6) * 200.0;
			heroLoader.y = -Std.int(idx / 6) * 140.0;
			heroWrap.scaleX = 2.48;
			heroWrap.scaleY = 2.48;
			heroWrap.x = cx - 248;
			heroWrap.y = baseCy - 178 + Math.sin(heroPhase * 0.52) * 3.0;
			heroWrap.visible = true;
		} else {
			heroWrap.visible = false;
		}
	}

	function drawFooter(fx:Float, fy:Float, fw:Float) {
		var cg = chrome.graphics;
		var barH = 38.0;
		fmt(tfFootLeft, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.75);
		tfFootLeft.x = fx + 4; tfFootLeft.width = 400;
		centerTf(tfFootLeft, fy, barH);

		var closeLbl = aboutOpen ? "BACK" : "CLOSE";
		// kind: "xb_a", "xb_b", "ps_x", "ps_o", "dpad", "ps_dpad", "pair_tag", "kb", "kb_pair", "kb_lr"
		var kinds:Array<String>;
		var keyTxts:Array<String>;
		var keyTxts2:Array<String>;
		var lblTxts:Array<String>;
		if (inputDev == "xbox") {
			kinds = ["xb_a", "dpad", "pair_tag", "xb_b"];
			keyTxts = ["A", "", "LB", "B"];
			keyTxts2 = ["", "", "RB", ""];
			lblTxts = ["SELECT", "CHANGE", "TABS", closeLbl];
		} else if (inputDev == "ps") {
			kinds = ["ps_x", "ps_dpad", "pair_tag", "ps_o"];
			keyTxts = ["", "", "L1", ""];
			keyTxts2 = ["", "", "R1", ""];
			lblTxts = ["SELECT", "CHANGE", "TABS", closeLbl];
		} else if (!aboutOpen && tabIdx == 4) {
			kinds = ["kb", "kb_pair", "kb_pair", "kb"];
			keyTxts = ["ENTER", radCalStage > 0 ? "L" : "[", "Q", "F12"];
			keyTxts2 = ["", radCalStage > 0 ? "R" : "]", "E", ""];
			lblTxts = ["SELECT", radCalStage > 0 ? "STEP" : "SUBMENU", "TABS", closeLbl];
		} else {
			kinds = ["kb", "kb_lr", "kb_pair", "kb"];
			keyTxts = ["ENTER", "", "Q", "F12"];
			keyTxts2 = ["", "", "E", ""];
			lblTxts = ["SELECT", "CHANGE", "TABS", closeLbl];
		}

		var rx = fx + fw - 4;
		var cy = fy + barH * 0.5;
		var i = kinds.length - 1;
		while (i >= 0) {
			var kind:String = kinds[i];
			var keyTxt:String = keyTxts[i];
			var keyTxt2:String = keyTxts2[i];
			var lblTxt:String = lblTxts[i];

			tfHints[i].text = lblTxt;
			fmt(tfHints[i], fHeadSemi, 25, COL_WHITE, TextFormatAlign.LEFT, 0.94);
			var lblW = tfHints[i].textWidth + 8.0;
			rx -= lblW;
			tfHints[i].x = rx; tfHints[i].width = lblW;
			centerTf(tfHints[i], fy, barH);
			tfHintGlyphs2[i].visible = false;

			if (kind == "xb_a" || kind == "xb_b") {
				// GTA VI Xbox color disc: solid green A / red-orange B disc, dark bold letter (~46% disc)
				var r = 15.0;
				var col = kind == "xb_a" ? 0x66B846 : 0xE0533C;
				rx -= (r * 2.0 + 10.0);
				var cx = rx + r;
				cg.beginFill(0x000000, 0.35);
				cg.drawCircle(cx, cy + 1.5, r);
				cg.endFill();
				cg.beginFill(col, 1.0);
				cg.drawCircle(cx, cy, r);
				cg.endFill();
				tfHintGlyphs[i].visible = true;
				tfHintGlyphs[i].text = keyTxt;
				fmt(tfHintGlyphs[i], fHeadBold, 19, 0x12141A, TextFormatAlign.CENTER);
				tfHintGlyphs[i].x = rx; tfHintGlyphs[i].width = r * 2.0;
				centerTf(tfHintGlyphs[i], cy - r, r * 2.0);
			} else if (kind == "ps_x" || kind == "ps_o") {
				// GTA VI / Vodka PlayStation disc: plain matte dark disc (no outer ring), colored outline symbol
				var r = 15.0;
				rx -= (r * 2.0 + 10.0);
				var cx = rx + r;
				cg.beginFill(0x000000, 0.35);
				cg.drawCircle(cx, cy + 1.5, r);
				cg.endFill();
				cg.beginFill(0x23252C, 0.96);
				cg.drawCircle(cx, cy, r);
				cg.endFill();
				if (kind == "ps_x") {
					var s = 6.3;
					cg.lineStyle(2.8, 0x5EA2FF, 1.0);
					cg.moveTo(cx - s, cy - s); cg.lineTo(cx + s, cy + s);
					cg.moveTo(cx + s, cy - s); cg.lineTo(cx - s, cy + s);
				} else {
					cg.lineStyle(2.6, 0xF06464, 1.0);
					cg.drawCircle(cx, cy, 7.2);
				}
				cg.lineStyle();
				tfHintGlyphs[i].visible = false;
			} else if (kind == "dpad") {
				// GTA VI white/grey cross D-pad (left/right bright, up/down dim)
				var sz = 30.0;
				rx -= (sz + 10.0);
				var cx = rx + sz * 0.5;
				var arm = 13.0;
				var hw = 4.2;
				cg.beginFill(0x000000, 0.35);
				cg.drawRoundRect(cx - hw, cy - arm + 1.5, hw * 2.0, arm * 2.0, 2, 2);
				cg.drawRoundRect(cx - arm, cy - hw + 1.5, arm * 2.0, hw * 2.0, 2, 2);
				cg.endFill();
				cg.beginFill(0x8A8A8A, 1.0);
				cg.drawRoundRect(cx - hw, cy - arm, hw * 2.0, arm * 2.0, 2, 2);
				cg.endFill();
				cg.beginFill(0xFFFFFF, 1.0);
				cg.drawRoundRect(cx - arm, cy - hw, arm * 2.0, hw * 2.0, 2, 2);
				cg.endFill();
				tfHintGlyphs[i].visible = false;
			} else if (kind == "ps_dpad") {
				// PlayStation 4 separate arrowheads (left/right #FFFFFF, up/down #8A8A8A)
				var sz = 30.0;
				rx -= (sz + 10.0);
				var cx = rx + sz * 0.5;
				cg.beginFill(0x8A8A8A, 1.0);
				cg.moveTo(cx - 4.0, cy - 13.5); cg.lineTo(cx + 4.0, cy - 13.5);
				cg.lineTo(cx + 4.0, cy - 7.5); cg.lineTo(cx, cy - 3.0); cg.lineTo(cx - 4.0, cy - 7.5);
				cg.lineTo(cx - 4.0, cy - 13.5);
				cg.moveTo(cx - 4.0, cy + 13.5); cg.lineTo(cx + 4.0, cy + 13.5);
				cg.lineTo(cx + 4.0, cy + 7.5); cg.lineTo(cx, cy + 3.0); cg.lineTo(cx - 4.0, cy + 7.5);
				cg.lineTo(cx - 4.0, cy + 13.5);
				cg.endFill();
				cg.beginFill(0xFFFFFF, 1.0);
				cg.moveTo(cx - 13.5, cy - 4.0); cg.lineTo(cx - 13.5, cy + 4.0);
				cg.lineTo(cx - 7.5, cy + 4.0); cg.lineTo(cx - 3.0, cy); cg.lineTo(cx - 7.5, cy - 4.0);
				cg.lineTo(cx - 13.5, cy - 4.0);
				cg.moveTo(cx + 13.5, cy - 4.0); cg.lineTo(cx + 13.5, cy + 4.0);
				cg.lineTo(cx + 7.5, cy + 4.0); cg.lineTo(cx + 3.0, cy); cg.lineTo(cx + 7.5, cy - 4.0);
				cg.lineTo(cx + 13.5, cy - 4.0);
				cg.endFill();
				tfHintGlyphs[i].visible = false;
			} else if (kind == "pair_tag") {
				// Two compact white Rockstar bumper tags (LB/RB slightly flatter pill; L1/R1 near-square)
				var isPsTag = inputDev == "ps";
				var kh = isPsTag ? 23.0 : 21.0;
				var kw = isPsTag ? 28.0 : 30.0;
				var rad = isPsTag ? 5.0 : 6.0;
				var gap = 5.0;
				var ky = cy - kh * 0.5;
				// Right tag (RB / R1)
				rx -= (kw + 10.0);
				cg.beginFill(0x000000, 0.32);
				cg.drawRoundRect(rx, ky + 1.5, kw, kh, rad, rad);
				cg.endFill();
				cg.beginFill(0xF2F4F8, 1.0);
				cg.drawRoundRect(rx, ky, kw, kh, rad, rad);
				cg.endFill();
				tfHintGlyphs2[i].visible = true;
				tfHintGlyphs2[i].text = keyTxt2;
				fmt(tfHintGlyphs2[i], fHeadBold, 15, 0x14171F, TextFormatAlign.CENTER);
				tfHintGlyphs2[i].x = rx; tfHintGlyphs2[i].width = kw;
				centerTf(tfHintGlyphs2[i], ky, kh);
				// Left tag (LB / L1)
				rx -= (kw + gap);
				cg.beginFill(0x000000, 0.32);
				cg.drawRoundRect(rx, ky + 1.5, kw, kh, rad, rad);
				cg.endFill();
				cg.beginFill(0xF2F4F8, 1.0);
				cg.drawRoundRect(rx, ky, kw, kh, rad, rad);
				cg.endFill();
				tfHintGlyphs[i].visible = true;
				tfHintGlyphs[i].text = keyTxt;
				fmt(tfHintGlyphs[i], fHeadBold, 15, 0x14171F, TextFormatAlign.CENTER);
				tfHintGlyphs[i].x = rx; tfHintGlyphs[i].width = kw;
				centerTf(tfHintGlyphs[i], ky, kh);
			} else if (kind == "kb_pair") {
				// Two compact solid white Rockstar PC keycaps side-by-side (Q / E or [ / ])
				var kh = 26.0;
				var kw = 26.0;
				var rad = 4.5;
				var gap = 5.0;
				var ky = cy - kh * 0.5;
				rx -= (kw + 10.0);
				cg.beginFill(0x000000, 0.32);
				cg.drawRoundRect(rx, ky + 1.5, kw, kh, rad, rad);
				cg.endFill();
				cg.beginFill(0xF2F4F8, 1.0);
				cg.drawRoundRect(rx, ky, kw, kh, rad, rad);
				cg.endFill();
				tfHintGlyphs2[i].visible = true;
				tfHintGlyphs2[i].text = keyTxt2;
				fmt(tfHintGlyphs2[i], fHeadBold, 16, 0x14171F, TextFormatAlign.CENTER);
				tfHintGlyphs2[i].x = rx; tfHintGlyphs2[i].width = kw;
				centerTf(tfHintGlyphs2[i], ky, kh);

				rx -= (kw + gap);
				cg.beginFill(0x000000, 0.32);
				cg.drawRoundRect(rx, ky + 1.5, kw, kh, rad, rad);
				cg.endFill();
				cg.beginFill(0xF2F4F8, 1.0);
				cg.drawRoundRect(rx, ky, kw, kh, rad, rad);
				cg.endFill();
				tfHintGlyphs[i].visible = true;
				tfHintGlyphs[i].text = keyTxt;
				fmt(tfHintGlyphs[i], fHeadBold, 16, 0x14171F, TextFormatAlign.CENTER);
				tfHintGlyphs[i].x = rx; tfHintGlyphs[i].width = kw;
				centerTf(tfHintGlyphs[i], ky, kh);
			} else if (kind == "kb_lr") {
				// Two compact solid white Rockstar PC arrow keycaps
				var kh = 26.0;
				var kw = 26.0;
				var rad = 4.5;
				var gap = 5.0;
				var ky = cy - kh * 0.5;
				rx -= (kw + 10.0);
				cg.beginFill(0x000000, 0.32);
				cg.drawRoundRect(rx, ky + 1.5, kw, kh, rad, rad);
				cg.endFill();
				cg.beginFill(0xF2F4F8, 1.0);
				cg.drawRoundRect(rx, ky, kw, kh, rad, rad);
				cg.endFill();
				cg.lineStyle(2.2, 0x14171F, 1.0);
				var cxr = rx + kw * 0.5;
				cg.moveTo(cxr - 2.5, cy - 4.5); cg.lineTo(cxr + 3.0, cy); cg.lineTo(cxr - 2.5, cy + 4.5);
				cg.lineStyle();

				rx -= (kw + gap);
				cg.beginFill(0x000000, 0.32);
				cg.drawRoundRect(rx, ky + 1.5, kw, kh, rad, rad);
				cg.endFill();
				cg.beginFill(0xF2F4F8, 1.0);
				cg.drawRoundRect(rx, ky, kw, kh, rad, rad);
				cg.endFill();
				cg.lineStyle(2.2, 0x14171F, 1.0);
				var cxl = rx + kw * 0.5;
				cg.moveTo(cxl + 2.5, cy - 4.5); cg.lineTo(cxl - 3.0, cy); cg.lineTo(cxl + 2.5, cy + 4.5);
				cg.lineStyle();
				tfHintGlyphs[i].visible = false;
			} else {
				// Solid white Rockstar PC keycap (ENTER, F12)
				tfHintGlyphs[i].visible = true;
				tfHintGlyphs[i].text = keyTxt;
				fmt(tfHintGlyphs[i], fHeadBold, 16, 0x14171F, TextFormatAlign.CENTER);
				var kw = Math.max(30.0, tfHintGlyphs[i].textWidth + 16.0);
				var kh = 26.0;
				var ky = cy - kh * 0.5;
				rx -= (kw + 10.0);
				cg.beginFill(0x000000, 0.32);
				cg.drawRoundRect(rx, ky + 1.5, kw, kh, 4.5, 4.5);
				cg.endFill();
				cg.beginFill(0xF2F4F8, 1.0);
				cg.drawRoundRect(rx, ky, kw, kh, 4.5, 4.5);
				cg.endFill();
				tfHintGlyphs[i].x = rx; tfHintGlyphs[i].width = kw;
				centerTf(tfHintGlyphs[i], ky, kh);
			}
			rx -= 24;
			i--;
		}
	}

	function actualRate(x:Float):Float {
		var c = rateCenter;
		var m = rateMax;
		var e = rateExpo / 100.0;
		var expof = x * (Math.pow(x, 5) * e + x * (1.0 - e));
		return x * c + Math.max(0.0, m - c) * expof;
	}
}
