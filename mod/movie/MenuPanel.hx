// GPL-3.0-or-later, with additional terms on credit, names and logos: see NOTICE.md.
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

@:font("SairaCondensed-Medium.ttf", " -~°×·¡¿À-ÿ–—")
class SairaCond500Font extends Font {}

@:font("SairaCondensed-SemiBold.ttf", " -~°×·¡¿À-ÿ–—")
class SairaCond600Font extends Font {}

@:font("SairaCondensed-Bold.ttf", " -~°×·¡¿À-ÿ–—")
class SairaCond700Font extends Font {}

@:font("Saira-Medium.ttf", " -~°×·¡¿À-ÿ–—")
class Saira500Font extends Font {}

@:font("Saira-SemiBold.ttf", " -~°×·¡¿À-ÿ–—")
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
	static var LANG_NAMES = ["English", "Español", "Português (BR)", "Français", "Deutsch", "简体中文", "日本語", "Українська"];
	static inline var TIP_BODY = "Enjoying LeonidaFPV, DJI Tools, and my other open-source projects? Donations help cover dev & AI tool costs so I can keep improving and building more.";

	static inline var KOFI_QR_25 = "1111111000010100001111111100000100000011110100000110111010111110111010111011011101010100110001011101101110101101000010101110110000010101110111010000011111111010101010101111111000000001110000010000000010111110011001100011111001001010001110000100100010111001100001001111011101110101001101100100100100011001011101101111001010111110010011000001010010101010000110001111010101110111010010110010000111110001100110110111111011111010000000000110010011000110001111111000001000101010111100000101111001110001101110111010111001111111101001011101010010000011011111101110101100111110000110110000010001010011111110011111111010100110000111111";

	var fHeadMed:String;  // Saira Condensed 500
	var fHeadSemi:String; // Saira Condensed 600
	var fHeadBold:String; // Saira Condensed 700
	var fBody:String;     // Saira 500
	var fOsd:String;      // Saira 600
	var fMono:String;     // DejaVuSans-Bold fallback (analog / betaflight)
	var allTfs:Array<TextField> = [];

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
	var tfModeTitle:Array<TextField> = [];
	var tfModeSub:Array<TextField> = [];
	var tfSpotSaveBtn:TextField;
	var tfSpotEmpty:TextField;
	var tfSpotName:Array<TextField> = [];
	var tfSpotSub:Array<TextField> = [];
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
	var tfRatesBoard:TextField;
	var tfRatesStatus:TextField;
	var tfRatesBtns:Array<TextField> = [];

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
	var radGimbalInfo:Array<Int> = [-1, 0, 0, 5, 25, 0]; // the last: a gamepad, 1 PlayStation, 2 Xbox
	var radStatusMsg:String = "";
	var radCalSecs:Int = 5;
	var radCalPilotLive:Bool = true;
	var radCalDone:Bool = false;
	var radCalLiveStatus:String = "";
	var radUbarVal:Array<Float> = [0.0, 0.0, 0.0, 0.0];
	var radUbarMin:Array<Float> = [-1.0, -1.0, -1.0, -1.0];
	var radUbarMax:Array<Float> = [1.0, 1.0, 1.0, 1.0];
	var radUbarActIdx:Int = -1;
	var radNeedSetup:Bool = false;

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
	var spotsFocused:Bool = false;
	var recRows:Array<Array<String>> = [];
	var recSel:Int = -1;
	var tfRecLbl:Array<TextField> = [];
	var tfRecVal:Array<TextField> = [];
	var tfRecChips:Array<Array<TextField>> = [];
	var spotItems:Array<Array<String>> = [];
	var spotEditIdx:Int = -1;
	var spotEditBuf:String = "";
	var spotHoverId:Int = 0;
	var spotClickId:Int = 0;
	var spotTotal:Int = 0;
	var spotScroll:Int = 0;
	var chevHoverSlot:Int = -1;
	var chevHoverDir:Int = 0;
	var aboutHoverId:Int = 0;
	var verStr:String = ""; // this build's, from Cargo.toml
	var newVer:String = ""; // a newer release, or empty
	var aboutSocUrl:String = "";
	var loadedAboutSocUrl:String = "";
	var ratesUiFocused:Bool = false;
	var ratesUiEditing:Bool = false;
	var ratesUiHover:Int = 0;
	var ratesUiValid:Int = 0;
	var ratesUiFbKind:Int = 0;
	var ratesUiFb:String = "";
	var ratesUiLines:Array<String> = [];
	var menuKeyLbl:String = "F12";
	var hotkeysUiFocused:Bool = false;
	var hotkeysUiPreset:String = "F-Keys";
	var hotkeysWaitIdx:Int = -1;
	var hotkeysKeys:Array<String> = ["F2", "F3", "F1", "R", "F12"];
	var hotkeysDirty:Bool = false;
	var hotkeysHover:Int = 0;
	var hotkeysSaved:Bool = false;
	var hotkeysLocked:Bool = false;
	var listHovered:Bool = false;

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
	var folded:haxe.ds.StringMap<String> = new haxe.ds.StringMap();
	/** Where the last draw put each row's chips (from the last one) and left arrow: " s1=766~850,690~760 v3=640". */
	public var hits:String = "";

	// GTA VI GPU-uploaded 24-frame 3D turntable sheet (1200x560 = 6x4 @ 200x140 via img://)
	var heroWrap:Sprite;
	var heroMask:Shape;
	var heroLoader:Loader;
	var heroImgUrl:String = "";
	var loadedHeroUrl:String = "";
	var heroBaseY:Float = 294;
	var radioImgUrl:String = "";
	var osdBgWrap:Sprite;
	var osdBgMask:Shape;
	var osdBgLoader:Loader;
	var osdBgUrl:String = "";
	var loadedOsdBgUrl:String = "";
	var osdOvWrap:Sprite;
	var osdOvMask:Shape;
	var osdOvLoaders:Array<Loader> = [];
	var osdOvLoaded:Array<String> = ["", "", "", "", ""];
	var osdOvUrl:String = "";
	var osdTricksLoader:Loader;
	var osdTricksLoaded:String = "";
	var osdTricksUrl:String = "";
	var aboutSocLoader:Loader;
	var bfont:Array<Int> = [];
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

	/** Lets go of the drone picture: the mod frees it shortly after (hero_tex.rs tick). */
	public function onClose() {
		if (loadedHeroUrl == "") return;
		loadedHeroUrl = "";
		heroImgUrl = "";
		heroWrap.visible = false;
		heroLoader.mask = null;
		if (heroLoader.parent == heroWrap) heroWrap.removeChild(heroLoader);
		try { heroLoader.unload(); } catch (_:Dynamic) {}
		heroLoader = new Loader();
		heroWrap.addChildAt(heroLoader, 0);
		heroLoader.mask = heroMask;
	}

	public function tickAnim() {
		if (!visible) return;
		if (!aboutOpen && tabIdx == 1) {
			heroPhase += 0.38;
			if (heroPhase >= 24.0) heroPhase -= 24.0;
			if (!dirtyAnim && loadedHeroUrl != "") {
				var idx = Std.int(heroPhase) % 24;
				heroLoader.x = -(idx % 6) * 500.0;
				heroLoader.y = -Std.int(idx / 6) * 350.0;
				heroWrap.y = heroBaseY - 178 + Math.sin(heroPhase * 0.52) * 3.0;
				return;
			}
			dirtyAnim = true;
		}
		if (!aboutOpen && tabIdx == 4 && (radSub == 0 || radSub == 2) && ctrlView.visible) {
			if (ctrlView.stepAnim(false)) dirtyAnim = true;
		}
		if (spotEditIdx >= 0 || ratesUiEditing) {
			dirtyAnim = true;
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
		I18n.register();
		fMono = monoFont;

		veil = new Shape();
		addChild(veil);

		stageRoot = new Sprite();
		addChild(stageRoot);

		chrome = new Shape();
		stageRoot.addChild(chrome);
		rowsGfx = new Shape();
		stageRoot.addChild(rowsGfx);

		osdBgWrap = new Sprite();
		osdBgLoader = new Loader();
		osdBgWrap.addChild(osdBgLoader);
		osdBgMask = new Shape();
		osdBgWrap.addChild(osdBgMask);
		osdBgLoader.mask = osdBgMask;
		osdBgWrap.visible = false;
		stageRoot.addChild(osdBgWrap);

		osdOvWrap = new Sprite();
		for (i in 0...5) {
			var ld = new Loader();
			ld.visible = false;
			osdOvWrap.addChild(ld);
			osdOvLoaders.push(ld);
		}
		osdTricksLoader = new Loader();
		osdTricksLoader.visible = false;
		osdOvWrap.addChild(osdTricksLoader);
		osdOvMask = new Shape();
		osdOvWrap.addChild(osdOvMask);
		osdOvWrap.mask = osdOvMask;
		osdOvWrap.visible = false;
		stageRoot.addChild(osdOvWrap);

		var bfHex = BFontData.HEX;
		var bi = 0;
		while (bi + 1 < bfHex.length) {
			bfont.push(Std.parseInt("0x" + bfHex.substr(bi, 2)));
			bi += 2;
		}

		rightGfx = new Shape();
		stageRoot.addChild(rightGfx);

		aboutSocLoader = new Loader();
		aboutSocLoader.visible = false;
		stageRoot.addChild(aboutSocLoader);

		ctrlView = new LiftoffController(fHeadSemi, fHeadMed);
		stageRoot.addChild(ctrlView);

		heroWrap = new Sprite();
		heroLoader = new Loader();
		heroWrap.addChild(heroLoader);
		heroMask = new Shape();
		heroMask.graphics.beginFill(0xFFFFFF, 1.0);
		heroMask.graphics.drawRect(0, 0, 500, 350);
		heroMask.graphics.endFill();
		heroWrap.addChild(heroMask);
		heroLoader.mask = heroMask;
		heroWrap.visible = false;
		stageRoot.addChild(heroWrap);

		tfBrand = mkTf(stageRoot, fHeadBold, 74, COL_WHITE, TextFormatAlign.LEFT);
		tfBrand.text = "LEONIDAFPV";
		tfBadge = mkTf(stageRoot, fHeadSemi, 20, COL_WHITE, TextFormatAlign.CENTER);
		tfBadge.text = T("DRONE MOD");
		tfSubBadge = mkTf(stageRoot, fHeadSemi, 20, COL_WHITE, TextFormatAlign.LEFT, 0.85);
		tfSubBadge.text = T("FPV SETTINGS");
		tfAboutBtn = mkTf(stageRoot, fHeadSemi, 22, COL_WHITE, TextFormatAlign.CENTER);
		tfAboutBtn.text = T("ABOUT");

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
		tfFootLeft.text = "LEONIDAFPV";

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
		for (i in 0...23) {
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
		tfRatesBoard = mkTf(stageRoot, fMono, 15, COL_WHITE, TextFormatAlign.LEFT, 0.90);
		tfRatesBoard.multiline = true;
		tfRatesBoard.wordWrap = true;
		tfRatesStatus = mkTf(stageRoot, fHeadSemi, 18, COL_WHITE, TextFormatAlign.LEFT, 0.95);
		for (i in 0...3) tfRatesBtns.push(mkTf(stageRoot, fHeadBold, 19, COL_WHITE, TextFormatAlign.CENTER));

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
		tfCalDialLbl.text = T("DIAL HARDWARE");
		for (i in 0...2) tfCalDialSeg.push(mkTf(stageRoot, fHeadSemi, 19, COL_WHITE, TextFormatAlign.CENTER));
		for (i in 0...6) {
			tfCalSumLbl.push(mkTf(stageRoot, fHeadMed, 16, COL_WHITE, TextFormatAlign.LEFT, 0.62));
			tfCalSumVal.push(mkTf(stageRoot, fHeadSemi, 22, COL_WHITE, TextFormatAlign.LEFT));
		}
		for (i in 0...4) {
			tfModeTitle.push(mkTf(stageRoot, fHeadBold, 24, COL_WHITE, TextFormatAlign.LEFT));
			var subTf = mkTf(stageRoot, fBody, 15, COL_WHITE, TextFormatAlign.LEFT, 0.80);
			subTf.wordWrap = true;
			subTf.multiline = true;
			tfModeSub.push(subTf);
		}
		tfSpotSaveBtn = mkTf(stageRoot, fHeadBold, 19, COL_WHITE, TextFormatAlign.CENTER);
		tfSpotSaveBtn.text = T("+ SAVE HERE");
		tfSpotEmpty = mkTf(stageRoot, fHeadMed, 20, COL_WHITE, TextFormatAlign.CENTER, 0.68);
		tfSpotEmpty.wordWrap = true;
		tfSpotEmpty.multiline = true;
		for (i in 0...6) {
			tfSpotName.push(mkTf(stageRoot, fHeadSemi, 24, COL_WHITE, TextFormatAlign.LEFT));
			tfSpotSub.push(mkTf(stageRoot, fHeadMed, 16, COL_WHITE, TextFormatAlign.LEFT, 0.58));
		}
		for (i in 0...7) {
			tfRecLbl.push(mkTf(stageRoot, fHeadSemi, 28, COL_WHITE, TextFormatAlign.LEFT));
			tfRecVal.push(mkTf(stageRoot, fHeadSemi, 26, COL_WHITE, TextFormatAlign.RIGHT));
			var chips:Array<TextField> = [];
			for (j in 0...4) chips.push(mkTf(stageRoot, fHeadSemi, 22, COL_WHITE, TextFormatAlign.CENTER));
			tfRecChips.push(chips);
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
		allTfs.push(tf);
		return tf;
	}

	// Menu text in the current language (I18n.hx, built from tools/i18n/menu.tsv).
	inline function T(s:String):String {
		return I18n.t(s, langIdx);
	}

	/** Semi-bold and bold Saira take the bold cut of a language's own font. */
	function isBold(fontName:String):Bool {
		return fontName != fHeadMed && fontName != fBody;
	}

	// Saira has only Latin letters: Chinese, Japanese and Ukrainian text uses that language's own font.
	function fmt(tf:TextField, fontName:String, size:Int, col:Int, align:TextFormatAlign, alpha = 1.0) {
		var keep = tf.text;
		tf.alpha = alpha;
		var alt = I18n.needsAlt(keep) ? I18n.altFont(langIdx, isBold(fontName)) : null;
		if (alt != null) fontName = alt;
		var f = new TextFormat(fontName, size, col, false, null, null, null, null, align);
		if (tf.multiline) f.leading = -Math.round(size * (alt != null ? I18n.altLeading(langIdx) : 0.42));
		tf.defaultTextFormat = f;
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

	/** A translation too long for its box gets smaller. Call it once the text and the width are set; English is left alone. */
	function refit(tf:TextField, fontName:String, maxSize:Int, minSize:Int, col:Int, align:TextFormatAlign, alpha = 1.0) {
		if (langIdx > 0) fitText(tf, fontName, maxSize, minSize, col, align, alpha);
	}

	/**
	 * Chinese and Japanese have no spaces, so a wrapped text breaks inside words. This breaks it after
	 * punctuation, or in Japanese where a new word starts. Call it after fmt(), before the height is set.
	 */
	function fold(tf:TextField, w:Float) {
		if (langIdx != 5 && langIdx != 6) return;
		var src = tf.text;
		var key = langIdx + "/" + Math.round(w) + "/" + src;
		var done = folded.get(key);
		if (done == null) {
			var out:Array<String> = [];
			for (par in src.split("\n")) foldLine(tf, par, w - 10.0, out);
			done = out.join("\n");
			folded.set(key, done);
		}
		tf.text = done;
	}

	function foldLine(tf:TextField, par:String, w:Float, out:Array<String>) {
		tf.wordWrap = false;
		while (true) {
			tf.text = par;
			var full = tf.textWidth;
			if (full <= w) break;
			var hard = 0, word = 0, stop = 0;
			var k = 1;
			while (k < par.length) {
				var kind = (k > 1 && par.charCodeAt(k - 1) == 32 && par.charCodeAt(k - 2) == 47) ? 1 : breakAt(par.charCodeAt(k - 1), par.charCodeAt(k));
				if (kind > 0) {
					tf.text = par.substr(0, k);
					var lw = tf.textWidth;
					if (lw > w) break;
					// Leave at least two or three letters for the next line
					if (full - lw > 80.0) {
						hard = k;
						if (kind > 1 && lw > w * 0.45) word = k;
						if (kind > 2 && lw > w * 0.55) stop = k;
					}
				}
				k++;
			}
			var at = stop > 0 ? stop : (word > 0 ? word : hard);
			if (at == 0) break;
			out.push(StringTools.rtrim(par.substr(0, at)));
			par = StringTools.ltrim(par.substr(at));
		}
		out.push(par);
		tf.wordWrap = true;
	}

	/** Whether a line can end between two letters: 0 no, 1 if it must, 2 between words, 3 after punctuation. */
	function breakAt(a:Int, b:Int):Int {
		if (b == 32 || isCloser(b) || b == 0x30FC || b == 0x30FB || isSmallKana(b)) return 0;
		if (a == 0xFF08 || a == 0x300C || a == 0x201C || a == 40) return 0;
		var kanaB = b >= 0x3041 && b <= 0x309F;
		if (kanaB && (a == 32 || a == 0xFF09 || a == 0x300D)) return 0;
		if (a == 0x30FB) return 2;
		if (a == 0xFF1A) return 1;
		if (isCloser(a)) return (a == 0x201D || a == 0x300D) ? 2 : 3;
		if (b == 0xFF08 || b == 0x300C || b == 0x201C) return 2;
		// "·" and "/" stay with the word before them
		if (a == 32) return (b == 0xB7 || b == 47) ? 0 : 2;
		if (a < 0x2E80 && b < 0x2E80) return 0;
		var kanaA = a >= 0x3041 && a <= 0x309F;
		if (kanaA && !kanaB) return 2;
		var kataA = a >= 0x30A1 && a <= 0x30FF;
		var kataB = b >= 0x30A1 && b <= 0x30FF;
		if ((kataA && kataB) || kanaB) return 0;
		return 1;
	}

	function isCloser(c:Int):Bool {
		return c == 0x3001 || c == 0x3002 || c == 0xFF0C || c == 0xFF1A || c == 0xFF1B || c == 0xFF01 || c == 0xFF1F
			|| c == 0xFF09 || c == 0x300D || c == 0x201D;
	}

	function isSmallKana(c:Int):Bool {
		return c == 0x3063 || c == 0x3083 || c == 0x3085 || c == 0x3087 || c == 0x30C3 || c == 0x30E3 || c == 0x30E5 || c == 0x30E7;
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
			if (langIdx < 0 || langIdx >= LANG_NAMES.length) langIdx = 0;
			osdLadder = h.length <= 29 || h[29] == "1";
			stickOverlay = h.length <= 30 || h[30] == "1";
			radioImgUrl = h.length > 31 ? safeStr(h[31]) : "";
			crosshairOn = h.length <= 32 || h[32] == "1";
			osdRadarMode = h.length > 33 ? safeInt(h[33], 0) : 0;
			if (osdRadarMode < 0 || osdRadarMode > 3) osdRadarMode = 0;
			osdMarker = h.length <= 34 || h[34] == "1";
			osdTricks = h.length <= 35 || h[35] == "1";
			osdBgUrl = h.length > 36 ? safeStr(h[36]) : "";
			osdOvUrl = h.length > 37 ? safeStr(h[37]) : "";
			menuKeyLbl = h.length > 38 && h[38] != "" ? safeStr(h[38]) : "F12";
			var hdrScrollTop = h.length > 39 ? safeInt(h[39], -1) : -1;
			if (hdrScrollTop >= 0) scrollTop = hdrScrollTop;
			listHovered = h.length > 40 && h[40] == "1";
			osdTricksUrl = h.length > 41 ? safeStr(h[41]) : "";
			ctrlView.setRadioImgUrl(radioImgUrl);
			spotsFocused = false;
			recRows = [];
			recSel = -1;
			spotItems = [];
			spotEditIdx = -1;
			spotEditBuf = "";
			spotHoverId = 0;
			spotClickId = 0;
			spotTotal = 0;
			spotScroll = 0;
			chevHoverSlot = -1;
			chevHoverDir = 0;
			aboutHoverId = 0;
			aboutSocUrl = "";
			ratesUiFocused = false;
			ratesUiEditing = false;
			ratesUiHover = 0;
			ratesUiValid = 0;
			ratesUiFbKind = 0;
			ratesUiFb = "";
			ratesUiLines = [];
			hotkeysUiFocused = false;
			hotkeysUiPreset = "F-Keys";
			hotkeysWaitIdx = -1;
			hotkeysKeys = ["F2", "F3", "F1", "R", "F12"];
			hotkeysDirty = false;
			hotkeysHover = 0;
			hotkeysSaved = false;
			hotkeysLocked = false;
			dbgPhase = "parse:rows";
			for (i in 1...lines.length) {
				var p = lines[i].split("\t");
				if (p.length >= 3 && p[0] == "ROW") {
					rowData.push([safeStr(p[1]), safeStr(p[2]), p.length > 3 ? safeStr(p[3]) : ""]);
				} else if (p.length >= 2 && p[0] == "REC") {
					recSel = safeInt(p[1], -1);
				} else if (p.length >= 4 && p[0] == "RECROW") {
					if (recRows.length < 7) recRows.push([safeStr(p[1]), safeStr(p[2]), safeStr(p[3])]);
				} else if (p.length >= 2 && p[0] == "SPOTS") {
					spotsFocused = p[1] == "1";
					if (p.length > 2 && p[2] != "") {
						var items = p[2].split(";");
						for (it in items) {
							if (it == "") continue;
							var cols = it.split("|");
							spotItems.push([
								cols.length > 0 ? safeStr(cols[0]) : T("FPV SPOT"),
								cols.length > 1 ? safeStr(cols[1]) : "-1",
								cols.length > 2 ? safeStr(cols[2]) : "0",
								cols.length > 3 ? safeStr(cols[3]) : "0",
							]);
						}
					}
					spotEditIdx = p.length > 3 ? safeInt(p[3], -1) : -1;
					spotEditBuf = p.length > 4 ? safeStr(p[4]) : "";
					spotHoverId = p.length > 5 ? safeInt(p[5], 0) : 0;
					spotClickId = p.length > 6 ? safeInt(p[6], 0) : 0;
					spotTotal = p.length > 7 ? safeInt(p[7], spotItems.length) : spotItems.length;
					spotScroll = p.length > 8 ? safeInt(p[8], 0) : 0;
				} else if (p.length >= 3 && p[0] == "CHEV") {
					chevHoverSlot = safeInt(p[1], -1);
					chevHoverDir = safeInt(p[2], 0);
				} else if (p.length >= 3 && p[0] == "VER") {
					verStr = "V" + safeStr(p[1]);
					newVer = up(safeStr(p[2]));
				} else if (p.length >= 2 && p[0] == "ABOUT_HOV") {
					aboutHoverId = safeInt(p[1], 0);
					aboutSocUrl = p.length > 2 ? safeStr(p[2]) : "";
				} else if (p.length >= 6 && p[0] == "RATES_UI") {
					ratesUiFocused = p[1] == "1" || p[1] == "2";
					ratesUiEditing = p[1] == "2";
					ratesUiHover = safeInt(p[2], 0);
					ratesUiValid = safeInt(p[3], 0);
					ratesUiFbKind = safeInt(p[4], 0);
					ratesUiFb = safeStr(p[5]);
					var rawLines = p.length > 6 ? safeStr(p[6]) : "";
					ratesUiLines = rawLines != "" ? rawLines.split("|") : [];
				} else if (p.length >= 5 && p[0] == "HOTKEYS") {
					hotkeysUiFocused = p[1] == "1" || p[1] == "2";
					hotkeysUiPreset = safeStr(p[2]);
					hotkeysWaitIdx = safeInt(p[3], -1);
					var ks = safeStr(p[4]).split(",");
					for (k in 0...5) hotkeysKeys[k] = k < ks.length && ks[k] != "" ? safeStr(ks[k]) : hotkeysKeys[k];
					hotkeysDirty = p.length > 5 && p[5] == "1";
					hotkeysHover = p.length > 6 ? safeInt(p[6], 0) : 0;
					hotkeysSaved = p.length > 7 && p[7] == "1";
					hotkeysLocked = p.length > 8 && p[8] == "1";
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
					radNeedSetup = p.length > 41 && p[41] == "1";
				}
			}
		} else {
			tabIdx = 0;
			aboutOpen = false;
			listHovered = false;
			osdTricksUrl = "";
			for (line in lines) {
				if (line == "") continue;
				var p = line.split("\t");
				rowData.push(["val", safeStr(p[0]), p.length > 1 ? safeStr(p[1]) : ""]);
			}
		}
		var isRadIdle = !aboutOpen && tabIdx == 4 && radCalStage == 0;
		var calSummary = !aboutOpen && tabIdx == 4 && radSub == 0 && radCalStage == 13;
		var calModePick = !aboutOpen && tabIdx == 4 && radSub == 0 && radCalStage == 11;
		var maxVis = calSummary ? 4 : (calModePick ? 6 : ((isRadIdle || rowData.length > 7) ? 8 : 7));
		if (rowData.length <= maxVis) scrollTop = 0;
		else if (scrollTop + maxVis > rowData.length) scrollTop = rowData.length - maxVis;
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
		tfRatesBoard.visible = false;
		tfRatesStatus.visible = false;
		for (i in 0...3) tfRatesBtns[i].visible = false;
		tfCamAngle.visible = false;
		tfCamFov.visible = false;
		tfCurveMax.visible = false;
		heroWrap.visible = false;
		osdBgWrap.visible = false;
		osdOvWrap.visible = false;
		aboutSocLoader.visible = false;
		tfAboutTitle.visible = false;
		tfAboutBody.visible = false;
		for (i in 0...2) tfAboutBtns[i].visible = false;
		for (i in 0...3) { tfAboutMetaLbl[i].visible = false; tfAboutMetaVal[i].visible = false; }
		tfSpotSaveBtn.visible = false;
		tfSpotEmpty.visible = false;
		for (i in 0...6) { tfSpotName[i].visible = false; tfSpotSub[i].visible = false; }
		for (i in 0...7) {
			tfRecLbl[i].visible = false;
			tfRecVal[i].visible = false;
			for (c in tfRecChips[i]) c.visible = false;
		}
	}

	// Drawn like the rows of the left list (drawLeftRows); menu.rs has their place in REC_TOP.
	function drawRecording(g:Graphics, px:Float, top:Float, pw:Float) {
		fmt(tfRightTitle, fHeadBold, 42, COL_WHITE, TextFormatAlign.LEFT);
		tfRightTitle.visible = true; tfRightTitle.text = T("RECORDING");
		tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw;
		refit(tfRightTitle, fHeadBold, 42, 29, COL_WHITE, TextFormatAlign.LEFT);
		tfRightTitle.height = tfRightTitle.textHeight + 10;
		var rh = 50.0;
		for (i in 0...recRows.length) {
			var ry = top + 64.0 + i * 56.0;
			var kind = recRows[i][0];
			var val = recRows[i][2];
			var focused = i == recSel;
			if (focused) gradFill(g, COL_PINK, COL_ORANGE, 1.0, 1.0, px, ry, pw, rh);
			else g.beginFill(COL_ROW, 0.72);
			g.drawRoundRect(px, ry, pw, rh, 9, 9);
			g.endFill();

			var end = px + pw - 22.0;
			if (kind == "tog") {
				var on = val == "1";
				var sw = 58.0; var sh = 32.0;
				end -= sw;
				var sy = ry + (rh - sh) * 0.5;
				g.beginFill(focused ? (on ? COL_WHITE : 0x000000) : (on ? COL_TEAL : COL_WHITE), focused && !on ? 0.22 : (on ? 1.0 : 0.18));
				g.drawRoundRect(end, sy, sw, sh, 32, 32);
				g.endFill();
				g.beginFill(focused && on ? COL_PINK : COL_WHITE, 1.0);
				g.drawCircle(end + (on ? sw - 16 : 16), sy + 16, 12);
				g.endFill();
			} else if (kind == "seg") {
				var sp = val.split("|");
				var active = safeInt(sp[0], 0);
				var opts = sp.length > 1 ? safeStr(sp[1]).split(",") : [];
				var j = opts.length - 1;
				hits += " r" + i + "=";
				while (j >= 0 && j < 4) {
					var tf = tfRecChips[i][j];
					var isOn = j == active;
					tf.visible = true;
					tf.text = up(T(safeStr(opts[j])));
					fmt(tf, fHeadSemi, 22, isOn ? 0x1A1220 : COL_WHITE, TextFormatAlign.CENTER, isOn || focused ? 1.0 : 0.7);
					var cw = Math.max(44.0, tf.textWidth + 28.0);
					hits += Math.round(end - cw) + "~" + Math.round(end) + ",";
					end -= cw;
					g.beginFill(isOn || !focused ? COL_WHITE : 0x000000, isOn ? 1.0 : (focused ? 0.18 : 0.08));
					g.drawRoundRect(end, ry + 8, cw, 34, 6, 6);
					g.endFill();
					tf.x = end; tf.width = cw;
					centerTf(tf, ry + 8, 34);
					end -= 6;
					j--;
				}
			} else {
				var tf = tfRecVal[i];
				drawChevron(g, px + pw - 28.0, ry + rh * 0.5, 1, COL_WHITE, focused ? 1.0 : 0.62);
				tf.visible = true;
				tf.text = up(T(val));
				tf.width = pw * 0.62;
				fitText(tf, fHeadSemi, 26, 16, COL_WHITE, TextFormatAlign.RIGHT, focused ? 1.0 : 0.62);
				var vw = Math.min(pw * 0.62, tf.textWidth + 10.0);
				end -= 12.0 + vw;
				tf.x = end; tf.width = vw;
				centerTf(tf, ry, rh);
			}
			var ltf = tfRecLbl[i];
			ltf.visible = true;
			ltf.text = up(T(recRows[i][1]));
			ltf.x = px + 22; ltf.width = Math.max(120.0, end - px - 38.0);
			fitText(ltf, fHeadSemi, 28, 20, COL_WHITE, TextFormatAlign.LEFT);
			centerTf(ltf, ry, rh);
		}
	}

	function drawChevron(g:Graphics, cx:Float, cy:Float, dir:Int, col:Int, a:Float) {
		g.lineStyle(2.4, col, a);
		g.moveTo(cx - dir * 4.0, cy - 6.0);
		g.lineTo(cx + dir * 4.0, cy);
		g.lineTo(cx - dir * 4.0, cy + 6.0);
		g.lineStyle();
	}

	function parseFloatCsv(s:String, dst:Array<Float>, def:Float) {
		var parts = safeStr(s).split(",");
		for (i in 0...dst.length) dst[i] = i < parts.length ? safeFloat(parts[i], def) : def;
	}

	/** An axis by its number, or a gamepad's trigger by its name. */
	function axisName(ax:Int):String {
		if (radGimbalInfo[5] > 0 && (ax == 4 || ax == 5)) {
			return radGimbalInfo[5] == 1 ? (ax == 4 ? "L2" : "R2") : (ax == 4 ? "LT" : "RT");
		}
		return T("AXIS ") + (ax + 1);
	}

	function parseIntCsv(s:String, dst:Array<Int>, def:Int) {
		var parts = safeStr(s).split(",");
		for (i in 0...dst.length) dst[i] = i < parts.length ? safeInt(parts[i], def) : def;
	}

	function redraw() {
		redrawInner();
		altFontPass();
	}

	// Text set after its fmt() call still holds Saira: give any such Chinese, Japanese or
	// Ukrainian text its own font so no letter is drawn blank.
	function altFontPass() {
		var med = I18n.altFont(langIdx, false);
		if (med == null) return;
		var bold = I18n.altFont(langIdx, true);
		for (tf in allTfs) {
			if (!tf.visible || !I18n.needsAlt(tf.text)) continue;
			var f = tf.getTextFormat();
			if (f.font == med || f.font == bold) continue;
			f.font = isBold(f.font) ? bold : med;
			tf.defaultTextFormat = f;
			tf.setTextFormat(f);
		}
	}

	function redrawInner() {
		tfCalDialLbl.text = T("DIAL HARDWARE");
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
		tfBadge.text = T("DRONE MOD ") + verStr;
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

		tfSubBadge.text = T("FPV SETTINGS");
		fmt(tfSubBadge, fHeadSemi, 20, COL_WHITE, TextFormatAlign.LEFT, 0.85);
		tfSubBadge.x = px; tfSubBadge.y = badgeY + badgeH + 4; // gap: 4px
		tfSubBadge.width = 220; tfSubBadge.height = tfSubBadge.textHeight + 10;
		refit(tfSubBadge, fHeadSemi, 20, 16, COL_WHITE, TextFormatAlign.LEFT, 0.85);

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

		tfAboutBtn.text = T("ABOUT");
		fmt(tfAboutBtn, fHeadSemi, 22, COL_WHITE, TextFormatAlign.LEFT, aboutOpen ? 1.0 : 0.88);
		tfAboutBtn.x = abX + 43; tfAboutBtn.width = abW - 50;
		refit(tfAboutBtn, fHeadSemi, 22, 16, COL_WHITE, TextFormatAlign.LEFT, aboutOpen ? 1.0 : 0.88);
		centerTf(tfAboutBtn, abY, abH);

		// .tabs { background: rgba(28, 22, 30, 0.62); border-radius: 14px 14px 0 0; padding: 0 12px; height: 76px; }
		var ty = fy + 98;
		var th:Float = 76;
		var tabW:Array<Float> = [];
		var totalTabW = 24.0; // padding: 0 12px
		for (i in 0...TABS.length) {
			var onTab = !aboutOpen && i == tabIdx;
			tfTabs[i].text = T(TABS[i]);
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
		hits = "";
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
		for (i in 0...4) { tfModeTitle[i].visible = false; tfModeSub[i].visible = false; }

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
				ptf.text = T(RAD_SUBS[i]);
				fmt(ptf, fHeadSemi, 20, COL_WHITE, TextFormatAlign.CENTER, on ? 1.0 : 0.72);
				ptf.x = spx; ptf.width = spw;
				refit(ptf, fHeadSemi, 20, 14, COL_WHITE, TextFormatAlign.CENTER, on ? 1.0 : 0.72);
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
			tfCalBadge.text = T(radCalStage == 12 ? "GIMBAL DIAL SETUP" : "CALIBRATION MODE");
			fmt(tfCalBadge, fHeadBold, 18, COL_WHITE, TextFormatAlign.CENTER);
			var bW = radCalStage == 12 ? 176.0 : 168.0;
			if (langIdx > 0) bW = Math.max(bW, tfCalBadge.textWidth + 28.0);
			var bH = 32.0;
			gradFill(rg, COL_CYAN, COL_PINK, 0.22, 0.24, lx, py + 22, bW, bH);
			rg.lineStyle(1, COL_CYAN, 0.45);
			rg.drawRoundRect(lx, py + 22, bW, bH, 7, 7);
			rg.endFill();
			rg.lineStyle();
			tfCalBadge.visible = true;
			tfCalBadge.x = lx; tfCalBadge.width = bW;
			centerTf(tfCalBadge, py + 22, bH);

			tfCalStep.visible = true;
			tfCalStep.text = radCalStage <= 10 ? (T("STEP ") + radCalStage + " / 10")
				: T(radCalStage == 11 ? "STICK MODE" : (radCalStage == 12 ? "GIMBAL DIAL" : "COMPLETE"));
			fmt(tfCalStep, fHeadSemi, 20, COL_CYAN, TextFormatAlign.RIGHT);
			tfCalStep.x = lx + lw - 200; tfCalStep.width = 200;
			refit(tfCalStep, fHeadSemi, 20, 16, COL_CYAN, TextFormatAlign.RIGHT);
			centerTf(tfCalStep, py + 22, bH);
		}

		if (calCardMode) {
			var cardY = py + 62.0;
			var cardH = radCalStage == 12 ? 276.0 : (radCalAlert ? 364.0 : 292.0);
			rg.beginFill(0x0C0910, 0.72);
			rg.lineStyle(1, COL_WHITE, 0.15);
			rg.drawRoundRect(lx, cardY, lw, cardH, 12, 12);
			rg.endFill();
			rg.lineStyle();

			tfCalTitle.visible = true;
			tfCalTitle.text = up(T(radCalTitle));
			fmt(tfCalTitle, fHeadBold, 34, COL_WHITE, TextFormatAlign.LEFT);
			tfCalTitle.x = lx + 24; tfCalTitle.y = cardY + 18; tfCalTitle.width = lw - 48;
			refit(tfCalTitle, fHeadBold, 34, 24, COL_WHITE, TextFormatAlign.LEFT);
			tfCalTitle.height = tfCalTitle.textHeight + 8;

			tfCalSub.visible = true;
			tfCalSub.text = T(radCalHint);
			fmt(tfCalSub, fBody, 17, COL_WHITE, TextFormatAlign.LEFT, 0.82);
			tfCalSub.x = lx + 24; tfCalSub.y = cardY + 56; tfCalSub.width = lw - 48;
			refit(tfCalSub, fBody, 17, 14, COL_WHITE, TextFormatAlign.LEFT, 0.82);
			tfCalSub.height = tfCalSub.textHeight + 6;

			// .cal-mbar (12px) + borderless .cal-cd (28px bold cyan/teal digit)
			var mY = radCalStage == 12 ? (cardY + 104.0) : (cardY + 94.0);
			var cdW = 42.0;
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
			centerTf(tfCalCd, mY, 28);

			tfCalStatL.visible = true;
			tfCalStatL.text = up(T(radCalLiveStatus));
			fmt(tfCalStatL, fHeadSemi, 17, radCalDone ? COL_TEAL : COL_CYAN, TextFormatAlign.LEFT);
			tfCalStatL.x = lx + 24; tfCalStatL.y = mY + 34; tfCalStatL.width = lw - 140;
			refit(tfCalStatL, fHeadSemi, 17, 14, radCalDone ? COL_TEAL : COL_CYAN, TextFormatAlign.LEFT);
			tfCalStatL.height = tfCalStatL.textHeight + 6;

			tfCalStatR.visible = true;
			tfCalStatR.text = radCalStage == 12
				? (radCalDone ? (radCalPct + "%") : T("LISTENING"))
				: (radCalPct > 0 ? (radCalPct + "%") : T("LISTENING"));
			fmt(tfCalStatR, fHeadSemi, 17, radCalDone ? COL_TEAL : COL_CYAN, TextFormatAlign.RIGHT);
			tfCalStatR.x = lx + lw - 124; tfCalStatR.y = mY + 34; tfCalStatR.width = 100;
			tfCalStatR.height = tfCalStatR.textHeight + 6;

			// 4 Universal Liftoff bars (.ubar-track: 22px tall, 4px radius, cyan border/tint, center line, 4x18 thumb)
			var uY = mY + 66.0;
			if (radCalStage == 12) {
				tfUbarLbl[0].visible = true;
				tfUbarLbl[0].text = T("GIMBAL DIAL");
				fmt(tfUbarLbl[0], fHeadSemi, 16, COL_CYAN, TextFormatAlign.LEFT);
				tfUbarLbl[0].x = lx + 24; tfUbarLbl[0].width = 166;
				centerTf(tfUbarLbl[0], uY, 22);

				var dax = (radGimbalInfo[0] >= 0 && radGimbalInfo[0] < 8) ? radGimbalInfo[0] : -1;
				if (dax < 0) {
					var lim = Std.int(Math.min(8, Math.max(4, radRawCnt)));
					var bestD = 0.05;
					dax = 4;
					for (k in 0...lim) {
						if (k == radStickAxes[0] || k == radStickAxes[1] || k == radStickAxes[2] || k == radStickAxes[3]) continue;
						var diff = Math.abs(radRawAxes[k] - radCenterAxes[k]);
						if (diff > bestD) { bestD = diff; dax = k; }
					}
				}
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

				// Dial hardware row cleanly separated below the bar (screen y = 580..618)
				var dRowY = cardY + 216.0;
				rg.beginFill(COL_WHITE, 0.12);
				rg.drawRect(lx + 24, dRowY - 12, lw - 48, 1);
				rg.endFill();
				tfCalDialLbl.visible = true;
				fmt(tfCalDialLbl, fHeadSemi, 19, COL_WHITE, TextFormatAlign.LEFT, 0.62);
				tfCalDialLbl.x = lx + 24; tfCalDialLbl.width = 240;
				centerTf(tfCalDialLbl, dRowY, 38);
				var hwOpts = [T("SCROLL"), T("SLIDER")];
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
				var uLabels = [T("LEFT HORIZONTAL"), T("LEFT VERTICAL"), T("RIGHT HORIZONTAL"), T("RIGHT VERTICAL")];
				for (i in 0...4) {
					var act = i == radUbarActIdx;
					tfUbarLbl[i].visible = true;
					tfUbarLbl[i].text = uLabels[i];
					fmt(tfUbarLbl[i], fHeadSemi, 15, act ? COL_CYAN : COL_WHITE, TextFormatAlign.LEFT, act ? 1.0 : 0.72);
					tfUbarLbl[i].x = lx + 24; tfUbarLbl[i].width = 166;
					refit(tfUbarLbl[i], fHeadSemi, 15, 13, act ? COL_CYAN : COL_WHITE, TextFormatAlign.LEFT, act ? 1.0 : 0.72);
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
					var wNames = [T("USE CURRENT CENTER"), T("+2% DEADZONE")];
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
						refit(tfCalWarnBtns[i], fHeadSemi, 17, 14, COL_WHITE, TextFormatAlign.CENTER);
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
					bt.text = lblU == "BACK" ? T("<- BACK") : up(T(safeStr(actRows[i][1])));
					fitText(bt, fHeadSemi, 20, 14, COL_WHITE, TextFormatAlign.CENTER, isCancel && !isFocus ? 0.62 : 0.92);
					bt.x = bx; bt.width = bw;
					refit(bt, fHeadSemi, 20, 14, COL_WHITE, TextFormatAlign.CENTER, isCancel && !isFocus ? 0.62 : 0.92);
					centerTf(bt, by, bh);
				}
			}

		dbgPhase = "rows:caption";
			tfCaption.x = lx; tfCaption.y = py + 532; tfCaption.width = lw;
			tfCaption.text = up(T(captionText));
			fmt(tfCaption, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			fold(tfCaption, lw);
			tfCaption.height = Math.max(48.0, tfCaption.textHeight + 14);
			return animating;
		}

		// Stage 11 Mode Selection: 2x2 grid matching design/menu-prototype/index.html
		if (calModePick) {
			var cardY = py + 62.0;
			var cardH = 344.0;
			rg.beginFill(0x0C0910, 0.72);
			rg.lineStyle(1, COL_WHITE, 0.15);
			rg.drawRoundRect(lx, cardY, lw, cardH, 12, 12);
			rg.endFill();
			rg.lineStyle();

			tfCalTitle.visible = true;
			tfCalTitle.text = T("CHOOSE STICK MODE");
			fmt(tfCalTitle, fHeadBold, 34, COL_WHITE, TextFormatAlign.LEFT);
			tfCalTitle.x = lx + 24; tfCalTitle.y = cardY + 18; tfCalTitle.width = lw - 48;
			refit(tfCalTitle, fHeadBold, 34, 24, COL_WHITE, TextFormatAlign.LEFT);
			tfCalTitle.height = tfCalTitle.textHeight + 8;

			tfCalSub.visible = true;
			tfCalSub.text = T("Pick the layout that matches your radio (move the sticks to test it).");
			fmt(tfCalSub, fBody, 17, COL_WHITE, TextFormatAlign.LEFT, 0.82);
			tfCalSub.x = lx + 24; tfCalSub.y = cardY + 58; tfCalSub.width = lw - 48;
			refit(tfCalSub, fBody, 17, 14, COL_WHITE, TextFormatAlign.LEFT, 0.82);
			tfCalSub.height = tfCalSub.textHeight + 8;

			var modes = [
				[T("MODE 1"), T("L: PITCH / YAW · R: THR / ROLL")],
				[T("MODE 2"), T("L: THR / YAW · R: PITCH / ROLL")],
				[T("MODE 3"), T("L: THR / ROLL · R: PITCH / YAW")],
				[T("MODE 4"), T("L: PITCH / ROLL · R: THR / YAW")],
			];
			var gx0 = lx + 24.0;
			var gy0 = cardY + 114.0;
			var cw = (lw - 48.0 - 12.0) * 0.5;
			var ch = 96.0;
			for (i in 0...4) {
				var col = i % 2;
				var row = Std.int(i / 2);
				var cx = gx0 + col * (cw + 12.0);
				var cy = gy0 + row * (ch + 12.0);
				var isFocus = selRow == i;
				var isSel = radStickMode == (i + 1);
				if (isFocus) {
					gradFill(rg, COL_PINK, COL_ORANGE, 0.92, 0.92, cx, cy, cw, ch);
					rg.lineStyle(1.5, COL_PINK, 0.95);
				} else if (isSel) {
					rg.beginFill(0x0E1B24, 0.82);
					rg.lineStyle(1.5, COL_CYAN, 0.85);
				} else {
					rg.beginFill(COL_ROW, 0.78);
					rg.lineStyle(1, COL_WHITE, 0.16);
				}
				rg.drawRoundRect(cx, cy, cw, ch, 9, 9);
				rg.endFill();
				rg.lineStyle();

				tfModeTitle[i].visible = true;
				tfModeTitle[i].text = modes[i][0];
				fmt(tfModeTitle[i], fHeadBold, 24, COL_WHITE, TextFormatAlign.LEFT);
				tfModeTitle[i].x = cx + 16; tfModeTitle[i].y = cy + 16; tfModeTitle[i].width = cw - 32;
				tfModeTitle[i].height = tfModeTitle[i].textHeight + 6;

				tfModeSub[i].visible = true;
				tfModeSub[i].text = modes[i][1];
				fmt(tfModeSub[i], fBody, 15, COL_WHITE, TextFormatAlign.LEFT, isFocus ? 0.94 : 0.76);
				tfModeSub[i].x = cx + 16; tfModeSub[i].y = cy + 48; tfModeSub[i].width = cw - 32;
				fold(tfModeSub[i], cw - 32);
				tfModeSub[i].height = tfModeSub[i].textHeight + 6;
			}

			var mBtns = [T("<- BACK"), T("CANCEL")];
			var bw = 114.0;
			var bGap = 10.0;
			var by = py + 462.0;
			var bh = 42.0;
			for (k in 0...2) {
				var bx = lx + k * (bw + bGap);
				var isCancel = k == 1;
				var isFocus = selRow == (4 + k);
				if (isFocus && (inputDev != "kb" || !isCancel)) {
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
				var bt = tfCalBtns[k];
				bt.visible = true;
				bt.text = mBtns[k];
				fitText(bt, fHeadSemi, 20, 14, COL_WHITE, TextFormatAlign.CENTER, isCancel && !isFocus ? 0.62 : 0.92);
				bt.x = bx; bt.width = bw;

				refit(bt, fHeadSemi, 20, 14, COL_WHITE, TextFormatAlign.CENTER, isCancel && !isFocus ? 0.62 : 0.92);
				centerTf(bt, by, bh);
			}

		dbgPhase = "rows:caption";
			tfCaption.x = lx; tfCaption.y = py + 532; tfCaption.width = lw;
			tfCaption.text = up(T(captionText));
			fmt(tfCaption, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			fold(tfCaption, lw);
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
				return (ch >= 0 && ch < 4 && radStickAxes[ch] >= 0) ? (T("AXIS ") + (radStickAxes[ch] + 1)) : (T("AXIS ") + ([1, 2, 3, 4][ch]));
			};
			var gTxt = (radGimbalInfo[0] >= 0) ? axisName(radGimbalInfo[0]) : T("NONE");
			var sumPairs = [
				[T("STICK MODE"), T("MODE ") + radStickMode],
				[T("ROLL"), axName(0)],
				[T("PITCH"), axName(1)],
				[T("THROTTLE"), axName(2)],
				[T("YAW"), axName(3)],
				[T("GIMBAL DIAL"), gTxt],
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
				refit(tfCalSumLbl[i], fHeadMed, 16, 13, COL_WHITE, TextFormatAlign.LEFT, 0.62);

				tfCalSumVal[i].visible = true;
				tfCalSumVal[i].text = sumPairs[i][1];
				fmt(tfCalSumVal[i], fHeadSemi, 22, COL_WHITE, TextFormatAlign.LEFT);
				tfCalSumVal[i].x = cx + 12; tfCalSumVal[i].y = cy + 28; tfCalSumVal[i].width = cw - 24; tfCalSumVal[i].height = 28;
				refit(tfCalSumVal[i], fHeadSemi, 22, 16, COL_WHITE, TextFormatAlign.LEFT);
			}
		}

		var top = calSummary ? (py + 250.0)
			: (calModePick ? (py + 76.0)
			: (isRad ? (py + 86.0) : (py + 44.0)));
		var compact = calSummary || calModePick || isRad || rowData.length > 7;
		var rh:Float = calSummary ? 50.0 : (calModePick ? 54.0 : (isRad ? 50.0 : (compact ? 52.0 : 60.0)));
		var gap:Float = calSummary || calModePick ? 8.0 : (isRad || compact ? 6.0 : 8.0);
		var maxVis = calSummary ? 4 : (calModePick ? 6 : (compact ? 8 : 7));
		if (rowData.length <= maxVis) scrollTop = 0;
		else if (scrollTop + maxVis > rowData.length) scrollTop = rowData.length - maxVis;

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
			ltf.text = up(T(label));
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
					vtf.text = T("SELECTED");
					fmt(vtf, fHeadSemi, 26, COL_WHITE, TextFormatAlign.RIGHT, focused ? 1.0 : 0.62);
					vtf.x = lx + lw - 148; vtf.width = 126;
					refit(vtf, fHeadSemi, 26, 20, COL_WHITE, TextFormatAlign.RIGHT, focused ? 1.0 : 0.62);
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
				hits += " s" + slot + "=";
				while (j >= 0 && j < 5) {
					var o = safeStr(opts[j]);
					var chTf = tfSegChips[slot][j];
					var isOn = j == active;
					chTf.visible = true;
					chTf.text = up(T(o));
					fmt(chTf, fHeadSemi, chipFont, isOn ? 0x1A1220 : COL_WHITE, TextFormatAlign.CENTER, isOn ? 1.0 : (focused ? 1.0 : 0.7));
					var cw = Math.max(44.0, chTf.textWidth + 28.0);
					hits += Math.round(cx - cw) + "~" + Math.round(cx) + ",";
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
				var showArrows = kind == "val";
				var showActChev = isAct && !(tabIdx == 4 && radSub == 2);
				var rightPad = showArrows ? 22.0 : (showActChev ? 12.0 : 0.0);
				vtf.visible = true;
				vtf.text = up(T(val));
				vtf.width = lw * 0.44;
				fitText(vtf, fHeadSemi, 26, 18, COL_WHITE, TextFormatAlign.RIGHT, focused ? 1.0 : 0.62);
				var valW = Math.min(lw * 0.44, vtf.textWidth + 10.0);
				ltf.width = Math.max(180.0, lw - valW - rightPad - (showArrows ? 26.0 : 0.0) - 54.0);
				fitText(ltf, fHeadSemi, maxLabelSize, 20, COL_WHITE, TextFormatAlign.LEFT);
				centerTf(ltf, ry, rh);
				vtf.x = lx + lw - 22 - rightPad - valW; vtf.width = valW;
				centerTf(vtf, ry, rh);
				var colChev = COL_WHITE;
				var alChev = focused ? 1.0 : 0.62;
				var cyChev = ry + rh * 0.5;
				if (showActChev || showArrows) {
					var rcx = lx + lw - 28.0;
					var rHov = showArrows && chevHoverSlot == slot && chevHoverDir == 1;
					if (rHov) {
						rg.beginFill(COL_WHITE, focused ? 0.22 : 0.14);
						rg.drawRoundRect(rcx - 14.0, cyChev - 15.0, 28.0, 30.0, 6.0, 6.0);
						rg.endFill();
					}
					drawChevron(rg, rcx, cyChev, 1, colChev, rHov ? 1.0 : alChev);
				}
				if (showArrows) {
					var lcx = vtf.x - 12.0;
					hits += " v" + slot + "=" + Math.round(lcx) + "~" + Math.round(lcx) + ",";
					var lHov = chevHoverSlot == slot && chevHoverDir == -1;
					if (lHov) {
						rg.beginFill(COL_WHITE, focused ? 0.22 : 0.14);
						rg.drawRoundRect(lcx - 14.0, cyChev - 15.0, 28.0, 30.0, 6.0, 6.0);
						rg.endFill();
					}
					drawChevron(rg, lcx, cyChev, -1, colChev, lHov ? 1.0 : alChev);
				}
			}
		}

		if (rowData.length > maxVis && listHovered) {
			var listH = maxVis * (rh + gap) - gap;
			var sbx = lx + lw + 10.0;
			rg.beginFill(COL_WHITE, 0.10);
			rg.drawRoundRect(sbx, top, 4.0, listH, 2.0, 2.0);
			rg.endFill();
			var thumbH = Math.max(36.0, listH * (maxVis / rowData.length));
			var maxTop = Math.max(1, rowData.length - maxVis);
			var thumbY = top + (listH - thumbH) * (scrollTop / maxTop);
			gradFill(rg, COL_PINK, COL_ORANGE, 0.90, 0.90, sbx, thumbY, 4.0, thumbH, Math.PI * 0.5);
			rg.drawRoundRect(sbx, thumbY, 4.0, thumbH, 2.0, 2.0);
			rg.endFill();
		}

		dbgPhase = "rows:caption";
		tfCaption.x = lx;
		tfCaption.y = py + 532;
		tfCaption.width = lw;
		tfCaption.text = up(T(captionText));
		fmt(tfCaption, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			fold(tfCaption, lw);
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
			tfRadMeta[0].visible = true; tfRadMeta[0].text = verStr + " · DERAFPV";
			tfRadMeta[0].x = px + pw - 190; tfRadMeta[0].y = top + 12; tfRadMeta[0].width = 190; tfRadMeta[0].height = tfRadMeta[0].textHeight + 8;

			tfRightSub.visible = true; tfRightSub.text = T("FPV DRONE MOD FOR GRAND THEFT AUTO VI");
			fmt(tfRightSub, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.65);
			tfRightSub.x = px; tfRightSub.y = top + 50; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 22, 15, COL_WHITE, TextFormatAlign.LEFT, 0.65);
			tfRightSub.height = tfRightSub.textHeight + 10;

			var cy = top + 96.0;
			var ch = 212.0;
			g.beginFill(0x0B0910, 0.45);
			g.lineStyle(1, COL_WHITE, 0.14);
			g.drawRoundRect(px, cy, pw, ch, 14, 14);
			g.endFill();
			g.lineStyle();

			// Real scannable 25x25 Ko-fi QR code (https://ko-fi.com/derafpv) in 152x152 white box
			var qBox = 152.0;
			var qx = px + 24.0;
			var qy = cy + (ch - qBox) * 0.5;
			g.beginFill(0xFFFFFF, 1.0);
			g.drawRoundRect(qx, qy, qBox, qBox, 10, 10);
			g.endFill();
			var cell = 5.04;
			var qox = qx + 13.0;
			var qoy = qy + 13.0;
			g.beginFill(0x14111A, 1.0);
			for (yy in 0...25) {
				for (xx in 0...25) {
					if (KOFI_QR_25.charAt(yy * 25 + xx) == "1") {
						g.drawRect(qox + xx * cell, qoy + yy * cell, cell, cell);
					}
				}
			}
			g.endFill();

			var bx = qx + qBox + 24.0;
			var bw = px + pw - 24.0 - bx;
			tfAboutTitle.visible = true;
			tfAboutTitle.text = T("SUPPORT DEVELOPMENT");
			fmt(tfAboutTitle, fHeadBold, 26, COL_WHITE, TextFormatAlign.LEFT);
			tfAboutTitle.x = bx; tfAboutTitle.y = cy + 26; tfAboutTitle.width = bw; tfAboutTitle.height = 34;
			refit(tfAboutTitle, fHeadBold, 26, 20, COL_WHITE, TextFormatAlign.LEFT);

			tfAboutBody.visible = true;
			tfAboutBody.text = T(TIP_BODY);
			fmt(tfAboutBody, fBody, 15, COL_WHITE, TextFormatAlign.LEFT, 0.85);
			fold(tfAboutBody, bw);
			tfAboutBody.x = bx; tfAboutBody.y = cy + 58; tfAboutBody.width = bw; tfAboutBody.height = 80;

			var kHov = aboutHoverId == 1 || selRow == 4;
			var ax = bx;
			var ay = cy + 144.0 - (kHov ? 1.5 : 0.0);
			if (kHov) {
				g.beginFill(COL_PINK, 0.24);
				g.drawRoundRect(ax - 3, ay - 3, bw + 6, 42, 11, 11);
				g.endFill();
			}
			gradFill(g, COL_PINK, COL_ORANGE, 1.0, 1.0, ax, ay, bw, 36);
			g.lineStyle(kHov ? 1.5 : 0, COL_WHITE, kHov ? 0.80 : 0.0);
			g.drawRoundRect(ax, ay, bw, 36, 8, 8);
			g.endFill();
			g.lineStyle();
			tfAboutBtns[0].visible = true;
			tfAboutBtns[0].text = "KO-FI.COM/DERAFPV";
			fitText(tfAboutBtns[0], fHeadSemi, 19, 14, COL_WHITE, TextFormatAlign.CENTER);
			tfAboutBtns[0].x = ax; tfAboutBtns[0].width = bw;
			centerTf(tfAboutBtns[0], ay, 36);

			// 3 Metadata columns below Support card with single shared top divider
			var my = cy + ch + 20.0;
			var mw = (pw - 24.0) / 3.0;
			g.beginFill(COL_WHITE, 0.14);
			g.drawRect(px, my, pw, 1);
			g.endFill();
			var mPairs = [
				[T("CREATOR"), "DERAFPV"],
				[T("VERSION"), verStr],
				[T("LANGUAGE"), up(LANG_NAMES[langIdx])],
			];
			for (i in 0...3) {
				var mx = px + i * (mw + 12.0);
				tfAboutMetaLbl[i].visible = true;
				tfAboutMetaLbl[i].text = mPairs[i][0];
				fmt(tfAboutMetaLbl[i], fHeadMed, 16, COL_WHITE, TextFormatAlign.LEFT, 0.62);
				tfAboutMetaLbl[i].x = mx; tfAboutMetaLbl[i].y = my + 12; tfAboutMetaLbl[i].width = mw; tfAboutMetaLbl[i].height = Math.max(26.0, tfAboutMetaLbl[i].textHeight + 10);

				tfAboutMetaVal[i].visible = true;
				tfAboutMetaVal[i].text = mPairs[i][1];
				fitText(tfAboutMetaVal[i], fHeadSemi, 22, 16, COL_WHITE, TextFormatAlign.LEFT);
				tfAboutMetaVal[i].x = mx; tfAboutMetaVal[i].y = my + 36; tfAboutMetaVal[i].width = mw; tfAboutMetaVal[i].height = Math.max(30.0, tfAboutMetaVal[i].textHeight + 10);
			}

			// 5 Big clickable website & social icons (@derafpv: baked from DeraFPV site SVGs)
			var iw = (pw - 48.0) / 5.0;
			var ih = 58.0;
			var iy = my + 84.0;
			var creatorFocus = selRow == 3;
			for (k in 0...5) {
				var sHov = aboutHoverId == (2 + k);
				var ix = px + k * (iw + 12.0);
				var sy = iy - (sHov ? 2.0 : 0.0);
				if (sHov) {
					g.beginFill(COL_PINK, 0.22);
					g.drawRoundRect(ix - 2, sy - 2, iw + 4, ih + 4, 12, 12);
					g.endFill();
				}
				g.beginFill(0x0B0910, sHov ? 0.78 : 0.56);
				g.lineStyle(sHov ? 1.8 : 1.0, sHov ? COL_PINK : (creatorFocus ? COL_ORANGE : COL_WHITE), sHov ? 0.95 : (creatorFocus ? 0.45 : 0.16));
				g.drawRoundRect(ix, sy, iw, ih, 10, 10);
				g.endFill();
				g.lineStyle();
			}
			if (aboutSocUrl != "") {
				aboutSocLoader.visible = true;
				aboutSocLoader.x = px;
				aboutSocLoader.y = iy;
				if (loadedAboutSocUrl != aboutSocUrl) {
					loadedAboutSocUrl = aboutSocUrl;
					try { aboutSocLoader.load(new URLRequest(aboutSocUrl)); } catch (_:Dynamic) {}
				}
			}
		} else if (tabIdx == 0 && recRows.length > 0) {
			drawRecording(g, px, top, pw);
		} else if (tabIdx == 0 && spotsFocused) {
			// SAVED FPV SPOTS MANAGER
			fmt(tfRightTitle, fHeadBold, 42, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true; tfRightTitle.text = T("SAVED FPV SPOTS");
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw - 180;
			refit(tfRightTitle, fHeadBold, 42, 28, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRightSub, fHeadMed, 20, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.visible = true;
			tfRightSub.text = (spotTotal > 0 ? spotTotal : spotItems.length) + T(" SAVED · HOLD F3 ON FOOT OR MAP");
			tfRightSub.x = px; tfRightSub.y = top + 48; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 20, 15, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.height = tfRightSub.textHeight + 8;

			// Top-right + SAVE HERE button
			var sbW = 168.0; var sbH = 38.0;
			var sbHover = spotHoverId == 1;
			var sbClick = spotClickId == 1;
			var sbX = px + pw - sbW;
			var sbY = top + 4.0 + (sbClick ? 1.5 : (sbHover ? -1.5 : 0.0));
			if (sbHover || sbClick) {
				g.beginFill(COL_PINK, sbClick ? 0.35 : 0.22);
				g.drawRoundRect(sbX - 3, sbY - 3, sbW + 6, sbH + 6, 11, 11);
				g.endFill();
			}
			gradFill(g, sbClick ? 0xFF66A8 : COL_PINK, sbClick ? 0xFF9F5A : COL_ORANGE, 1.0, 1.0, sbX, sbY, sbW, sbH);
			g.lineStyle(sbHover ? 1.5 : 0, COL_WHITE, sbHover ? 0.65 : 0.0);
			g.drawRoundRect(sbX, sbY, sbW, sbH, 8, 8);
			g.endFill();
			g.lineStyle();
			tfSpotSaveBtn.visible = true;
			tfSpotSaveBtn.text = T("+ SAVE HERE");
			fmt(tfSpotSaveBtn, fHeadBold, 19, COL_WHITE, TextFormatAlign.CENTER);
			tfSpotSaveBtn.x = sbX; tfSpotSaveBtn.width = sbW;
			refit(tfSpotSaveBtn, fHeadBold, 19, 14, COL_WHITE, TextFormatAlign.CENTER);
			centerTf(tfSpotSaveBtn, sbY, sbH);

			var sy = top + 96.0;
			if (spotItems.length == 0) {
				g.beginFill(0x0B0910, 0.52);
				g.lineStyle(1, COL_WHITE, 0.14);
				g.drawRoundRect(px, sy, pw, 124, 12, 12);
				g.endFill();
				g.lineStyle();
				tfSpotEmpty.visible = true;
				tfSpotEmpty.text = up(T("NO FPV SPOTS SAVED YET\nCLICK + SAVE HERE OR HOLD F3 ON FOOT / MAP"));
				fmt(tfSpotEmpty, fHeadMed, 20, COL_WHITE, TextFormatAlign.CENTER, 0.68);
			fold(tfSpotEmpty, pw - 48);
				tfSpotEmpty.x = px + 24; tfSpotEmpty.y = sy + 36; tfSpotEmpty.width = pw - 48;
				tfSpotEmpty.height = tfSpotEmpty.textHeight + 10;
			} else {
				var maxSpots = Std.int(Math.min(6, spotItems.length));
				for (i in 0...maxSpots) {
					var it = spotItems[i];
					var cy = sy + i * 72.0;
					var ch = 62.0;
					var isEditing = (spotEditIdx == spotScroll + i);
					var rowHov = spotHoverId >= 10 + i * 3 && spotHoverId <= 10 + i * 3 + 2;
					g.beginFill(0x0B0910, isEditing ? 0.78 : (rowHov ? 0.68 : 0.56));
					g.lineStyle(1, COL_WHITE, isEditing ? 0.24 : (rowHov ? 0.28 : 0.14));
					g.drawRoundRect(px, cy, pw, ch, 10, 10);
					g.endFill();
					g.lineStyle();

					if (isEditing) {
						var inpX = px + 14.0;
						var inpY = cy + 12.0;
						var inpW = pw - 178.0;
						var inpH = 38.0;
						g.beginFill(0x000000, 0.36);
						g.lineStyle(1.4, COL_PINK, 0.65);
						g.drawRoundRect(inpX, inpY, inpW, inpH, 6, 6);
						g.endFill();
						g.lineStyle();
						tfSpotName[i].visible = true;
						var blinkCaret = (Std.int(flash.Lib.getTimer() / 500) % 2 == 0) ? "|" : "";
						tfSpotName[i].text = up(spotEditBuf) + blinkCaret;
						tfSpotName[i].x = inpX + 10; tfSpotName[i].width = inpW - 20;
						fitText(tfSpotName[i], fHeadSemi, 22, 16, COL_WHITE, TextFormatAlign.LEFT);
						centerTf(tfSpotName[i], inpY, inpH);
						tfSpotSub[i].visible = false;
					} else {
						tfSpotName[i].visible = true;
						tfSpotName[i].text = up(it[0]);
						tfSpotName[i].x = px + 18; tfSpotName[i].width = pw - 176;
						fitText(tfSpotName[i], fHeadSemi, 24, 18, COL_WHITE, TextFormatAlign.LEFT);
						tfSpotName[i].height = tfSpotName[i].textHeight + 4;

						var distVal = safeInt(it[1], -1);
						var distTxt = distVal >= 0 ? (distVal + T(" M AWAY · ")) : "";
						tfSpotSub[i].visible = true;
						tfSpotSub[i].text = distTxt + "X " + it[2] + ", Y " + it[3];
						fmt(tfSpotSub[i], fHeadMed, 16, COL_WHITE, TextFormatAlign.LEFT, 0.58);
						tfSpotSub[i].x = px + 18; tfSpotSub[i].width = pw - 176;
						tfSpotSub[i].height = tfSpotSub[i].textHeight + 4;

						var lineGap = -7.0;
						var blockH = tfSpotName[i].textHeight + lineGap + tfSpotSub[i].textHeight;
						var startY = cy + (ch - blockH) * 0.5 - 2.5;
						tfSpotName[i].y = startY;
						tfSpotSub[i].y = startY + tfSpotName[i].textHeight + lineGap;
					}

					var baseBtnY = cy + 12.0;
					var btnW = 38.0; var btnH = 38.0;
					var delX = px + pw - 14.0 - btnW;
					var renX = delX - 8.0 - btnW;
					var jmpX = renX - 8.0 - btnW;

					var jmpId = 10 + i * 3;
					var renId = jmpId + 1;
					var delId = jmpId + 2;

					// Jump / Teleport (location pin / warp arrow) button
					var jH = spotHoverId == jmpId;
					var jC = spotClickId == jmpId;
					var jY = baseBtnY + (jC ? 1.5 : (jH ? -1.5 : 0.0));
					g.beginFill(COL_CYAN, jC ? 0.45 : (jH ? 0.30 : 0.15));
					g.lineStyle(jH || jC ? 1.5 : 1, COL_CYAN, jH || jC ? 1.0 : 0.48);
					g.drawRoundRect(jmpX, jY, btnW, btnH, 7, 7);
					g.endFill();
					var jcx = jmpX + btnW * 0.5; var jcy = jY + btnH * 0.5;
					g.lineStyle(2.0, jH || jC ? COL_WHITE : COL_CYAN, 0.98);
					g.drawCircle(jcx, jcy - 3.5, 5.2);
					g.moveTo(jcx - 4.6, jcy - 0.5); g.lineTo(jcx, jcy + 7.5); g.lineTo(jcx + 4.6, jcy - 0.5);
					g.lineStyle();
					g.beginFill(jH || jC ? COL_WHITE : COL_CYAN, 0.98);
					g.drawCircle(jcx, jcy - 3.5, 1.8);
					g.endFill();

					// Rename (pencil / check when editing) button
					var rH = spotHoverId == renId;
					var rC = spotClickId == renId;
					var rY = baseBtnY + (rC ? 1.5 : (rH ? -1.5 : 0.0));
					g.beginFill(isEditing ? COL_PINK : COL_WHITE, isEditing ? 0.28 : (rC ? 0.32 : (rH ? 0.20 : 0.08)));
					g.lineStyle(rH || rC || isEditing ? 1.5 : 1, isEditing ? COL_PINK : COL_WHITE, isEditing ? 0.85 : (rH || rC ? 0.65 : 0.20));
					g.drawRoundRect(renX, rY, btnW, btnH, 7, 7);
					g.endFill();
					var pcx = renX + btnW * 0.5; var pcy = rY + btnH * 0.5;
					g.lineStyle(2.0, COL_WHITE, 0.95);
					if (isEditing) {
						g.moveTo(pcx - 6.0, pcy + 0.5); g.lineTo(pcx - 1.5, pcy + 5.0); g.lineTo(pcx + 6.5, pcy - 5.0);
					} else {
						g.moveTo(pcx - 5.5, pcy + 5.5); g.lineTo(pcx - 4.5, pcy + 1.5);
						g.lineTo(pcx + 3.0, pcy - 6.0); g.lineTo(pcx + 6.0, pcy - 3.0);
						g.lineTo(pcx - 1.5, pcy + 4.5); g.lineTo(pcx - 5.5, pcy + 5.5);
					}
					g.lineStyle();

					// Delete (trash) button
					var dH = spotHoverId == delId;
					var dC = spotClickId == delId;
					var dY = baseBtnY + (dC ? 1.5 : (dH ? -1.5 : 0.0));
					g.beginFill(COL_RED, dC ? 0.45 : (dH ? 0.32 : 0.16));
					g.lineStyle(dH || dC ? 1.5 : 1, COL_RED, dH || dC ? 1.0 : 0.48);
					g.drawRoundRect(delX, dY, btnW, btnH, 7, 7);
					g.endFill();
					var tcx = delX + btnW * 0.5; var tcy = dY + btnH * 0.5;
					g.lineStyle(2.0, dH || dC ? COL_WHITE : COL_RED, 0.96);
					g.moveTo(tcx - 6.5, tcy - 4.5); g.lineTo(tcx + 6.5, tcy - 4.5);
					g.moveTo(tcx - 2.8, tcy - 4.5); g.lineTo(tcx - 1.8, tcy - 7.5); g.lineTo(tcx + 1.8, tcy - 7.5); g.lineTo(tcx + 2.8, tcy - 4.5);
					g.drawRect(tcx - 4.5, tcy - 4.5, 9.0, 11.5);
					g.moveTo(tcx - 1.5, tcy - 1.5); g.lineTo(tcx - 1.5, tcy + 4.2);
					g.moveTo(tcx + 1.5, tcy - 1.5); g.lineTo(tcx + 1.5, tcy + 4.2);
					g.lineStyle();
				}
				if (spotTotal > 6) {
					var trX = px + pw + 8.0;
					var trW = 5.0;
					var trH = 6.0 * 72.0 - 10.0;
					g.beginFill(COL_WHITE, 0.12);
					g.drawRoundRect(trX, sy, trW, trH, 3, 3);
					g.endFill();
					var thumbH = Math.max(36.0, trH * (6.0 / spotTotal));
					var maxSc = Math.max(1, spotTotal - 6);
					var thumbY = sy + (trH - thumbH) * Math.min(1.0, Math.max(0.0, spotScroll / maxSc));
					gradFill(g, COL_PINK, COL_ORANGE, 0.92, 0.92, trX, thumbY, trW, thumbH);
					g.drawRoundRect(trX, thumbY, trW, thumbH, 3, 3);
					g.endFill();
				}
			}
		} else if (tabIdx == 0) {
			// FLY SUMMARY
			fmt(tfRightTitle, fHeadBold, 44, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true; tfRightTitle.text = up(droneTitle);
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw;
			refit(tfRightTitle, fHeadBold, 44, 30, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRightSub, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.visible = true; tfRightSub.text = up(T(flightState));
			tfRightSub.x = px; tfRightSub.y = top + 50; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 22, 15, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.height = tfRightSub.textHeight + 10;

			var sumRows = [
				[T("FLIGHT MODE"), up(T(modeLabel))],
				["OSD", up(T(osdLabel))],
				[T("CAMERA"), up(T(camSummary))],
				[T("VIDEO"), up(T(videoSummary))],
				[T("RADIO"), up(T(radioName))],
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
					var dotY = tfSumRight[i].y + 2.0 + tfSumRight[i].textHeight * 0.52;
					g.beginFill(radioConn ? (radNeedSetup ? COL_AMBER : COL_GREEN) : COL_RED, 1.0);
					g.drawCircle(px + pw - tfSumRight[i].textWidth - 18, dotY, 6);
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
				var lbl = T(droneStats[i][0]);
				var val = droneStats[i][1];
				if (val == "" || val == "—") continue;
				g.beginFill(barColors[i], 1.0);
				g.drawRect(cx, cy + 4, 4, 58);
				g.endFill();
				fmt(tfStatSmall[i], fHeadMed, 20, COL_WHITE, TextFormatAlign.LEFT, 0.62);
				tfStatSmall[i].visible = true; tfStatSmall[i].text = lbl;
				tfStatSmall[i].x = cx + 16; tfStatSmall[i].y = cy; tfStatSmall[i].width = cw - 16; tfStatSmall[i].height = tfStatSmall[i].textHeight + 8;

				tfStatBig[i].visible = true; tfStatBig[i].text = up(T(val));
				tfStatBig[i].x = cx + 16; tfStatBig[i].y = cy + 25; tfStatBig[i].width = cw - 16;
				fitText(tfStatBig[i], fHeadSemi, 32, 20, COL_WHITE, TextFormatAlign.LEFT);
				tfStatBig[i].height = tfStatBig[i].textHeight + 10;
			}
		} else if (tabIdx == 2) {
			// OSD LIVE PREVIEW (1:1 HUD OVER SHARED BG-4.PNG BACKDROP)
			fmt(tfRightTitle, fHeadBold, 44, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true; tfRightTitle.text = up(osdLabel);
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw;
			refit(tfRightTitle, fHeadBold, 44, 30, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRightSub, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.visible = true; tfRightSub.text = T("LIVE PREVIEW · ") + up(T(videoSummary));
			tfRightSub.x = px; tfRightSub.y = top + 50; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 22, 15, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.height = tfRightSub.textHeight + 10;

			var frameX = px; var oy = top + 106; var frameW = pw; var oh = pw * 9.0 / 16.0;
			var isDigital = safeStr(videoSummary).toLowerCase().indexOf("digital") >= 0;
			var isAnalog = safeStr(videoSummary).toLowerCase().indexOf("analog") >= 0;
			var ow = isWide ? frameW : (oh * 4.0 / 3.0);
			var ox = isWide ? frameX : (frameX + (frameW - ow) * 0.5);

			// Solid dark base + pillarbox frame on chrome (behind osdBgWrap) so the backdrop stays bright
			var cg = chrome.graphics;
			cg.beginFill(0x07060A, 0.96);
			cg.drawRoundRect(frameX, oy, frameW, oh, 12, 12);
			cg.endFill();

			if (osdBgUrl != "") {
				osdBgWrap.visible = true;
				osdBgWrap.x = frameX;
				osdBgWrap.y = oy;
				osdBgLoader.scaleX = frameW / 640.0;
				osdBgLoader.scaleY = oh / 360.0;
				var mg = osdBgMask.graphics;
				mg.clear();
				mg.beginFill(0xFFFFFF, 1.0);
				if (isWide) mg.drawRoundRect(0, 0, frameW, oh, 12, 12);
				else mg.drawRect(ox - frameX, 0, ow, oh);
				mg.endFill();
				if (loadedOsdBgUrl != osdBgUrl) {
					loadedOsdBgUrl = osdBgUrl;
					try { osdBgLoader.load(new URLRequest(osdBgUrl)); } catch (_:Dynamic) {}
				}
			} else {
				gradFill(g, 0x2A1A36, 0x160E1E, 1.0, 1.0, ox, oy, ow, oh, Math.PI * 0.5);
				roundRectComplex(g, ox, oy, ow, oh, isWide ? 12 : 0, isWide ? 12 : 0, isWide ? 12 : 0, isWide ? 12 : 0);
				g.endFill();
			}

			// Analog video look: radial corner vignette + field scanlines (Osd.hx drawLines)
			if (isAnalog) {
				var mVign = new Matrix();
				mVign.createGradientBox(ow * 1.25, oh * 1.35, 0, ox - ow * 0.125, oy - oh * 0.175);
				g.beginGradientFill(GradientType.RADIAL, [0x000000, 0x000000, 0x000000], [0.0, 0.08, 0.42], [0, 170, 255], mVign);
				g.drawRect(ox, oy, ow, oh);
				g.endFill();
				g.beginFill(0x252D38, 0.08);
				g.drawRect(ox, oy, ow, oh);
				g.endFill();
				var scanY = oy + 4.0;
				while (scanY < oy + oh - 3.0) {
					g.beginFill(0x100C18, 0.14);
					g.drawRect(ox, scanY, ow, 2.0);
					g.endFill();
					scanY += 5.0;
				}
			}
			g.lineStyle(1, COL_WHITE, 0.16);
			g.drawRoundRect(frameX, oy, frameW, oh, 12, 12);
			g.lineStyle();

			if (osdMode != 5) {
				var showOv = (osdOvUrl != "" && osdMode >= 0 && osdMode < 5) || (osdTricks && osdTricksUrl != "");
				if (showOv) {
					osdOvWrap.visible = true;
					osdOvWrap.x = ox;
					osdOvWrap.y = oy;
					var om = osdOvMask.graphics;
					om.clear();
					om.beginFill(0xFFFFFF, 1.0);
					if (isWide) om.drawRoundRect(0, 0, ow, oh, 12, 12);
					else om.drawRect(0, 0, ow, oh);
					om.endFill();
					for (i in 0...5) {
						var ld = osdOvLoaders[i];
						ld.visible = (i == osdMode && osdOvUrl != "");
						if (ld.visible) {
							if (i == 2) {
								var sideA1 = Math.min(ow, oh);
								ld.x = (ow - sideA1) * 0.5;
								ld.y = (oh - sideA1) * 0.5;
								ld.scaleX = sideA1 / 360.0;
								ld.scaleY = sideA1 / 360.0;
							} else {
								ld.x = 0;
								ld.y = 0;
								ld.scaleX = ow / 640.0;
								ld.scaleY = oh / 360.0;
							}
							if (osdOvLoaded[i] != osdOvUrl) {
								osdOvLoaded[i] = osdOvUrl;
								try { ld.load(new URLRequest(osdOvUrl)); } catch (_:Dynamic) {}
							}
						}
					}
					osdTricksLoader.visible = osdTricks && osdTricksUrl != "";
					if (osdTricksLoader.visible) {
						osdTricksLoader.scaleX = ow / 640.0;
						osdTricksLoader.scaleY = oh / 360.0;
						if (osdTricksLoaded != osdTricksUrl) {
							osdTricksLoaded = osdTricksUrl;
							try { osdTricksLoader.load(new URLRequest(osdTricksUrl)); } catch (_:Dynamic) {}
						}
					}
				}
				var setPrev = function(i:Int, txt:String, x:Float, y:Float, w:Float, sz:Int, align:TextFormatAlign, col:Int = 0xFFFFFF, useMono:Bool = false) {
					if (i >= tfPreview.length) return;
					var tf = tfPreview[i];
					tf.visible = true;
					tf.text = txt;
					fmt(tf, useMono ? fMono : fOsd, sz, col, align);
					tf.x = x; tf.y = y; tf.width = w; tf.height = tf.textHeight + 8;
				};

				var scO = Math.min(oh / 1080.0, ow / 1920.0);
				if (stickOverlay) {
					// 1:1 Top-center Vice sticks matching Osd.hx::drawSticks()
					var sb = Math.max(24.0, 88.0 * scO);
					var gapS = Math.max(6.0, 24.0 * scO);
					var sy = oy + (osdMode == 2 ? Math.max(70.0, oh * 0.22) : (osdRadarMode == 0 ? 34.0 : 12.0));
					var sxL = ox + ow * 0.5 - sb - gapS * 0.5;
					var sxR = ox + ow * 0.5 + gapS * 0.5;
					for (k in 0...2) {
						var bx = k == 0 ? sxL : sxR;
						var col = k == 0 ? COL_PINK : COL_ORANGE;
						g.beginFill(0x18101C, 0.68);
						g.lineStyle(1.4, col, 0.85);
						g.drawRoundRect(bx, sy, sb, sb, 6, 6);
						g.endFill();
						g.lineStyle(1, COL_WHITE, 0.20);
						g.moveTo(bx + sb * 0.5, sy + 4); g.lineTo(bx + sb * 0.5, sy + sb - 4);
						g.moveTo(bx + 4, sy + sb * 0.5); g.lineTo(bx + sb - 4, sy + sb * 0.5);
						g.lineStyle();
						g.beginFill(COL_WHITE, 1.0);
						g.drawCircle(bx + sb * 0.5, sy + sb * (k == 0 ? 0.62 : 0.5), Math.max(2.2, 3.6 * scO));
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
				if (osdRadarMode == 0) {
					var rw = Math.min(ow * 0.62, 240.0);
					var rx = ox + (ow - rw) * 0.5;
					var ry = oy + 6.0;
					var lineY = ry + 6.0;
					var iconY = lineY + 11.0;
					var pcx = ox + ow * 0.5;
					// Thin GTA VI horizontal track bar
					g.beginFill(0x161920, 0.48);
					g.lineStyle(0.8, 0xFFFFFF, 0.12);
					g.drawRoundRect(rx, lineY - 1.0, rw, 2.0, 1, 1);
					g.endFill();
					g.lineStyle();
					// Circular white-arrow center heading puck
					g.beginFill(0x000000, 0.90);
					g.drawCircle(pcx, lineY, 5.8);
					g.endFill();
					g.beginFill(0x1E2128, 0.94);
					g.drawCircle(pcx, lineY, 4.6);
					g.endFill();
					g.beginFill(COL_WHITE, 0.96);
					g.moveTo(pcx, lineY - 2.8); g.lineTo(pcx + 2.2, lineY + 2.2); g.lineTo(pcx, lineY + 1.1); g.lineTo(pcx - 2.2, lineY + 2.2); g.lineTo(pcx, lineY - 2.8);
					g.endFill();
					// Amber (H) badge + snug distance
					var hpx = rx + rw * 0.65;
					g.beginFill(0x000000, 0.88);
					g.drawCircle(hpx, iconY, 5.6);
					g.endFill();
					AntigravityIcons.draw(g, AntigravityIcons.HOME_CIRCLE_H, hpx - 4.6, iconY - 4.6, 9.2 / 24.0, 0xFFAE2B, 1.0, false);
					// Teal-pin GTA VI waypoint badge (matching (H) size)
					var wpx = rx + rw * 0.30;
					AntigravityIcons.drawWaypointBadge(g, wpx, iconY, 5.6);
					setPrev(17, "W       N       E", rx + 6, iconY - 6.0, rw - 12, 9, TextFormatAlign.CENTER, COL_WHITE);
					setPrev(18, "75m", hpx - 20, iconY + 6.5, 40, 8, TextFormatAlign.CENTER, COL_WHITE);
				}
				if (osdMarker) {
					var pxM = ox + ow * 0.28;
					var pyM = oy + oh * 0.56;
					AntigravityIcons.draw(g, AntigravityIcons.HOME_CIRCLE_H, pxM - 8.5, pyM - 8.5, 17.0 / 24.0, 0xFFAE2B, 1.0, true);
					setPrev(19, "42m", pxM - 36, pyM - 24, 72, 11, TextFormatAlign.CENTER, 0xFFAE2B);
				}
			}
		} else if (tabIdx == 3) {
			// CAMERA: SIDE VIEW UPTILT & FOV CONE
			fmt(tfRightTitle, fHeadBold, 44, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true; tfRightTitle.text = T("CAMERA");
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw;
			refit(tfRightTitle, fHeadBold, 44, 30, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRightSub, fHeadMed, 22, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.visible = true; tfRightSub.text = T("SIDE VIEW: UPTILT AND FIELD OF VIEW");
			tfRightSub.x = px; tfRightSub.y = top + 50; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 22, 15, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.height = tfRightSub.textHeight + 10;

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

			// Detailed 5" FPV freestyle quad side profile (pivoted lens tracks animTilt live)
			var qx = cx - 24.0; var qy = cy + 6.0;

			// Rear SMA + lollipop VTX antenna
			g.lineStyle(2.4, 0x9CA3AF, 0.92);
			g.moveTo(qx - 46, qy - 6);
			g.lineTo(qx - 66, qy - 28);
			g.lineStyle();
			g.beginFill(0x1E1E28, 1.0);
			g.lineStyle(1.6, COL_PINK, 0.95);
			g.drawCircle(qx - 69, qy - 31, 6.0);
			g.endFill();
			g.lineStyle();

			// Carbon fiber arms & bottom plate
			g.beginFill(0x171821, 1.0);
			g.lineStyle(1.5, 0x64748B, 0.85);
			g.drawRoundRect(qx - 64, qy + 2, 128, 8, 4, 4);
			g.endFill();
			g.lineStyle();

			// Central FC/ESC stack + standoffs
			g.beginFill(0x232635, 1.0);
			g.drawRoundRect(qx - 26, qy - 9, 44, 11, 2, 2);
			g.endFill();
			g.beginFill(COL_CYAN, 0.92);
			g.drawRoundRect(qx - 18, qy - 5, 14, 2.5, 1, 1);
			g.endFill();
			g.beginFill(0x94A3B8, 0.88);
			g.drawRect(qx - 40, qy - 11, 3.5, 13);
			g.drawRect(qx + 18, qy - 11, 3.5, 13);
			g.endFill();

			// Top carbon plate
			g.beginFill(0x1D1F2A, 1.0);
			g.lineStyle(1.2, 0x94A3B8, 0.75);
			g.drawRoundRect(qx - 46, qy - 13, 82, 4.5, 2, 2);
			g.endFill();
			g.lineStyle();

			// Top-mounted 6S LiPo battery pack + strap
			g.beginFill(0x12131B, 1.0);
			g.lineStyle(1.4, 0x475569, 0.85);
			g.drawRoundRect(qx - 38, qy - 29, 50, 16, 4, 4);
			g.endFill();
			g.lineStyle();
			gradFill(g, COL_PINK, COL_ORANGE, 0.95, 0.95, qx - 18, qy - 30, 9, 18);
			g.drawRoundRect(qx - 18, qy - 30, 9, 18, 2, 2);
			g.endFill();

			// Front & rear brushless motor bells + hubs
			for (mx in [qx - 54.0, qx + 54.0]) {
				g.beginFill(0x272A38, 1.0);
				g.lineStyle(1.4, COL_TEAL, 0.90);
				g.drawRoundRect(mx - 8, qy - 10, 16, 12, 3, 3);
				g.endFill();
				g.lineStyle();
				g.beginFill(0xE2E8F0, 0.95);
				g.drawRoundRect(mx - 2.5, qy - 15, 5, 5, 1.5, 1.5);
				g.endFill();
				// Spinning propeller disc + tip highlights
				g.beginFill(COL_TEAL, 0.24);
				g.drawEllipse(mx - 34, qy - 19, 68, 6.5);
				g.endFill();
				g.lineStyle(1.6, COL_CYAN, 0.65);
				g.moveTo(mx - 32, qy - 15.8); g.lineTo(mx + 32, qy - 15.8);
				g.lineStyle();
			}

			// Articulated FPV camera housing + lens barrel rotated live by animTilt (-t)
			var ct = Math.cos(-t); var st = Math.sin(-t);
			var rotX = function(lx:Float, ly:Float):Float return cx + lx * ct - ly * st;
			var rotY = function(lx:Float, ly:Float):Float return cy + lx * st + ly * ct;
			// Camera side cage
			g.beginFill(0x1E202C, 1.0);
			g.lineStyle(1.6, COL_WHITE, 0.85);
			g.moveTo(rotX(-11, -9), rotY(-11, -9));
			g.lineTo(rotX(5, -9), rotY(5, -9));
			g.lineTo(rotX(5, 9), rotY(5, 9));
			g.lineTo(rotX(-11, 9), rotY(-11, 9));
			g.lineTo(rotX(-11, -9), rotY(-11, -9));
			g.endFill();
			// Lens barrel
			g.beginFill(0x0E1017, 1.0);
			g.lineStyle(1.6, COL_PINK, 0.95);
			g.moveTo(rotX(5, -6), rotY(5, -6));
			g.lineTo(rotX(13, -7), rotY(13, -7));
			g.lineTo(rotX(13, 7), rotY(13, 7));
			g.lineTo(rotX(5, 6), rotY(5, 6));
			g.lineTo(rotX(5, -6), rotY(5, -6));
			g.endFill();
			// Coated lens glass highlight
			g.lineStyle(2.2, COL_CYAN, 0.95);
			g.moveTo(rotX(13, -5.5), rotY(13, -5.5));
			g.lineTo(rotX(13, 5.5), rotY(13, 5.5));
			g.lineStyle();
			// Pivot pin
			g.beginFill(COL_PINK, 1.0);
			g.drawCircle(cx - 2, cy, 2.8);
			g.endFill();

			fmt(tfCamAngle, fHeadSemi, 38, COL_WHITE, TextFormatAlign.RIGHT);
			tfCamAngle.visible = true; tfCamAngle.text = Math.round(uptilt) + (uptilt < 0 ? T("° TILT") : T("° UPTILT"));
			tfCamAngle.x = gx + gw - 245; tfCamAngle.y = gy + gh - 96; tfCamAngle.width = 220;
			refit(tfCamAngle, fHeadSemi, 38, 28, COL_WHITE, TextFormatAlign.RIGHT); tfCamAngle.height = tfCamAngle.textHeight + 8;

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
			tfRightTitle.text = up(!radioConn ? T("   NO CONTROLLER DETECTED") : (radNeedSetup ? T("   CONTROLLER NOT CALIBRATED") : "   " + T(radioName)));
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw - 190;
			fitText(tfRightTitle, fHeadBold, 42, 24, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;
			var dotY0 = tfRightTitle.y + 4.0 + tfRightTitle.textHeight * 0.52;
			g.beginFill(!radioConn ? COL_RED : (radNeedSetup ? COL_AMBER : COL_GREEN), 1.0);
			g.drawCircle(px + 9, dotY0, 6);
			g.endFill();

			fmt(tfRadMeta[0], fHeadSemi, 20, COL_CYAN, TextFormatAlign.RIGHT, 0.95);
			tfRadMeta[0].visible = true;
			tfRadMeta[0].text = T("MODE ") + radStickMode + " · DZ " + radDzPct + "%";
			tfRadMeta[0].x = px + pw - 190; tfRadMeta[0].y = top + 12; tfRadMeta[0].width = 190;
			refit(tfRadMeta[0], fHeadSemi, 20, 16, COL_CYAN, TextFormatAlign.RIGHT, 0.95); tfRadMeta[0].height = tfRadMeta[0].textHeight + 8;

			fmt(tfRightSub, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.68);
			tfRightSub.visible = true;
			tfRightSub.text = up(!radioConn
				? T("PLUG IN A DJI RC3 OR USB CONTROLLER TO BEGIN CALIBRATION")
				: (radNeedSetup && radCalStage == 0 ? T("PRESS START CALIBRATION TO SET UP YOUR RADIO") : T(radCalHint)));
			tfRightSub.x = px; tfRightSub.y = top + 48; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 21, 15, COL_WHITE, TextFormatAlign.LEFT, 0.68);
			tfRightSub.height = tfRightSub.textHeight + 8;

			// Borderless full-bleed controller viewport below header (strictly clipped above center_alert)
			var vx = px - 14; var vy = top + 88; var vw = pw + 28; var vh = radCalAlert ? 394.0 : 454.0;
			var useRawSticks = (radCalStage >= 1 && radCalStage <= 11) && radRawCnt >= 4;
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
				tfRadAlert.text = T("PROBLEMS CENTERING STICKS? PICK USE CURRENT CENTER OR INCREASE DEADZONE");
				fitText(tfRadAlert, fHeadSemi, 18, 13, 0xFFF3D6, TextFormatAlign.CENTER);
				tfRadAlert.x = px + 10; tfRadAlert.width = pw - 20;
				centerTf(tfRadAlert, ay, 40);
			}
		} else if (radSub == 1) {
			// SUBMENU 1: LIVE BETAFLIGHT MULTI-AXIS RATES & CURVE
			var rTypes = ["BETAFLIGHT", "RACEFLIGHT", "KISS", "ACTUAL", "QUICK"];
			var rtName = rTypes[Std.int(Math.max(0, Math.min(4, radRatesType)))];
			var axNames = [T("ROLL"), T("PITCH"), T("YAW")];
			var axCols = [COL_PINK, COL_ORANGE, COL_CYAN];
			var curAx = Std.int(Math.max(0, Math.min(2, radRateAxis)));

			fmt(tfRightTitle, fHeadBold, 42, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true;
			tfRightTitle.text = rtName + T(" RATES");
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw - 180;
			refit(tfRightTitle, fHeadBold, 42, 28, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRadMeta[0], fHeadSemi, 20, axCols[curAx], TextFormatAlign.RIGHT);
			tfRadMeta[0].visible = true;
			tfRadMeta[0].text = T("EDITING: ") + axNames[curAx];
			tfRadMeta[0].x = px + pw - 180; tfRadMeta[0].y = top + 12; tfRadMeta[0].width = 180;
			refit(tfRadMeta[0], fHeadSemi, 20, 16, axCols[curAx], TextFormatAlign.RIGHT); tfRadMeta[0].height = tfRadMeta[0].textHeight + 6;

			fmt(tfRightSub, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.65);
			tfRightSub.visible = true;
			tfRightSub.text = radRatesValid ? T("LIVE BETAFLIGHT TUNING SYNCED") : T("PRESET PREVIEW (SPAWN QUAD TO EDIT LIVE)");
			tfRightSub.x = px; tfRightSub.y = top + 48; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 21, 15, COL_WHITE, TextFormatAlign.LEFT, 0.65);
			tfRightSub.height = tfRightSub.textHeight + 8;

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
			tfCurveMax.text = axNames[curAx] + T(" MAX ") + Math.round(radMaxDps[curAx]) + T("°/S · LIVE ") + Math.round(curDps) + "°/S";
			tfCurveMax.x = gx + 18; tfCurveMax.y = gy + 14; tfCurveMax.width = 400;
			refit(tfCurveMax, fHeadSemi, 22, 18, COL_WHITE, TextFormatAlign.LEFT); tfCurveMax.height = tfCurveMax.textHeight + 8;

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
				tfRadMeta[i + 1].text = i < 3 ? (axNames[i] + " " + Math.round(radMaxDps[i]) + "°") : T("THROTTLE");
				tfRadMeta[i + 1].x = kx + 12; tfRadMeta[i + 1].y = cardY + 10; tfRadMeta[i + 1].width = cardW - 24;
				refit(tfRadMeta[i + 1], fHeadSemi, 18, 14, i < 3 ? axCols[i] : COL_TEAL, TextFormatAlign.LEFT); tfRadMeta[i + 1].height = tfRadMeta[i + 1].textHeight + 6;

				fmt(tfRadRaw[i], fHeadMed, 17, COL_WHITE, TextFormatAlign.LEFT, 0.82);
				tfRadRaw[i].visible = true;
				tfRadRaw[i].text = i < 3
					? ("RC " + Std.int(radRcRate[i]) + " · SR " + Std.int(radSrate[i]) + "\n" + T("EXPO ") + Std.int(radExpo[i]) + "%")
					: (T("MID ") + Std.int(radThrMid) + "%\n" + T("EXPO ") + Std.int(radThrExpo) + "%");
				tfRadRaw[i].wordWrap = true;
				tfRadRaw[i].multiline = true;
				tfRadRaw[i].x = kx + 12; tfRadRaw[i].y = cardY + 38; tfRadRaw[i].width = cardW - 24; tfRadRaw[i].height = 46;
			}
		} else if (radSub == 2) {
			// SUBMENU 2: CONTROL (SIDE-BY-SIDE 3D CONTROLLER + CHANNEL BARS, BUTTONS & ROLE CARDS)
			fmt(tfRightTitle, fHeadBold, 40, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true;
			tfRightTitle.text = up(radioConn ? T("   CONTROLLER BINDINGS") : T("   NO CONTROLLER DETECTED"));
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw;
			refit(tfRightTitle, fHeadBold, 40, 28, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;
			var dotY2 = tfRightTitle.y + 4.0 + tfRightTitle.textHeight * 0.52;
			g.beginFill(!radioConn ? COL_RED : (radNeedSetup ? COL_AMBER : COL_GREEN), 1.0);
			g.drawCircle(px + 9, dotY2, 6);
			g.endFill();

			fmt(tfRightSub, fHeadMed, 20, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.visible = true;
			tfRightSub.text = radioConn
				? (up(T(radioName)) + (radNeedSetup ? " · " + T("NOT CALIBRATED") : T(" LIVE")))
				: T("NO CONTROLLER DETECTED · CLICK ANY CONTROL ON LEFT");
			tfRightSub.x = px; tfRightSub.y = top + 48; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 20, 15, COL_WHITE, TextFormatAlign.LEFT, 0.62);
			tfRightSub.height = tfRightSub.textHeight + 8;

			var ctrlW = 244.0;
			var vx = px; var vy = top + 82.0; var vh = 212.0;
			var mCtrl = new Matrix();
			mCtrl.createGradientBox(ctrlW - 16, 64, 0, vx + 8, vy + vh - 48);
			g.beginGradientFill(GradientType.RADIAL, [COL_PINK, COL_GLASS], [0.32, 0.0], [0, 255], mCtrl);
			g.drawEllipse(vx + 8, vy + vh - 48, ctrlW - 16, 64);
			g.endFill();

			ctrlView.visible = true;
			ctrlView.setViewport(vx, vy, ctrlW, vh);
			ctrlView.updateState(6, 0, 0, 0, animYaw, animThr, animRoll, animPitch, rcBtns, radGimbalInfo[4], radioConn, T("CONTROL"), T("CHANNELS LIVE"), true);

			var chX = px + ctrlW + 20.0;
			var chW = pw - ctrlW - 20.0;
			var chNames = [T("THROTTLE"), T("YAW"), T("PITCH"), T("ROLL")];
			var chVals = [animThr, animYaw, animPitch, animRoll];
			var by = top + 84.0;
			for (i in 0...4) {
				var frac = Math.max(0.0, Math.min(1.0, (chVals[i] + 1.0) * 0.5));
				fmt(tfRadioBarsLbl[i], fHeadMed, 18, COL_WHITE, TextFormatAlign.LEFT, 0.72);
				tfRadioBarsLbl[i].visible = true; tfRadioBarsLbl[i].text = chNames[i];
				tfRadioBarsLbl[i].x = chX; tfRadioBarsLbl[i].y = by; tfRadioBarsLbl[i].width = 140;
				refit(tfRadioBarsLbl[i], fHeadMed, 18, 14, COL_WHITE, TextFormatAlign.LEFT, 0.72); tfRadioBarsLbl[i].height = tfRadioBarsLbl[i].textHeight + 6;

				fmt(tfRadioBarsVal[i], fHeadSemi, 19, COL_WHITE, TextFormatAlign.RIGHT);
				tfRadioBarsVal[i].visible = true; tfRadioBarsVal[i].text = Std.string(Math.round(1000 + frac * 1000));
				tfRadioBarsVal[i].x = chX + chW - 72; tfRadioBarsVal[i].y = by; tfRadioBarsVal[i].width = 72; tfRadioBarsVal[i].height = tfRadioBarsVal[i].textHeight + 6;

				var barY = by + 29.0;
				g.beginFill(COL_WHITE, 0.14);
				g.drawRoundRect(chX, barY, chW, 10, 5, 5);
				g.endFill();
				if (frac > 0.01) {
					gradFill(g, COL_CYAN, COL_PINK, 1.0, 1.0, chX, barY, chW * frac, 10);
					g.drawRoundRect(chX, barY, chW * frac, 10, 5, 5);
					g.endFill();
				}
				g.beginFill(COL_WHITE, 1.0);
				g.drawCircle(chX + chW * frac, barY + 5, 5.5);
				g.endFill();
				by += 54.0;
			}

			var bnames = ["B1", "B2", "B3", "B4", "B5", "B6", "B7", "B8"];
			var bGap = 8.0;
			var bw = (pw - 7.0 * bGap) / 8.0;
			var bpy = top + 314.0;
			var bh = 34.0;
			for (i in 0...8) {
				var bpx = px + i * (bw + bGap);
				var pressed = (rcBtns & (1 << i)) != 0;
				tfRcBtns[i].visible = true; tfRcBtns[i].text = bnames[i];
				fmt(tfRcBtns[i], fHeadSemi, 17, pressed ? 0x10201E : COL_WHITE, TextFormatAlign.CENTER, pressed ? 1.0 : 0.72);
				g.beginFill(pressed ? COL_TEAL : COL_WHITE, pressed ? 1.0 : 0.10);
				g.drawRoundRect(bpx, bpy, bw, bh, 6, 6);
				g.endFill();
				tfRcBtns[i].x = bpx; tfRcBtns[i].width = bw;
				centerTf(tfRcBtns[i], bpy, bh);
			}

			// 6 role cards (plain-English labels, no AUX1..6 prefix)
			var auxRole = [T("ARM"), T("MODE"), T("BEEP"), T("TURTLE"), T("AIR"), "OSD"];
			var ay0 = top + 362.0;
			var aw = (pw - 20.0) / 3.0;
			var ah = 42.0;
			for (i in 0...6) {
				var colIdx = i % 3;
				var rowIdx = Std.int(i / 3);
				var ax = px + colIdx * (aw + 10.0);
				var ay = ay0 + rowIdx * (ah + 10.0);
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
				var modeTag = T(auxMode == 2 ? "HOLD" : (auxMode == 1 ? "TGL" : "SW"));
				tfRadAux[i].text = auxRole[i] + "  ·  " + (waiting ? T("WAIT...") : (bTag == "-" ? T("NONE") : (bTag + " " + modeTag)));
				fitText(tfRadAux[i], fHeadSemi, 17, 13, active ? COL_TEAL : (waiting ? COL_AMBER : COL_WHITE), TextFormatAlign.LEFT, active || waiting ? 1.0 : 0.80);
				tfRadAux[i].x = ax + 10; tfRadAux[i].width = aw - 20;
				refit(tfRadAux[i], fHeadSemi, 17, 13, active ? COL_TEAL : (waiting ? COL_AMBER : COL_WHITE), TextFormatAlign.LEFT, active || waiting ? 1.0 : 0.80);
				centerTf(tfRadAux[i], ay, ah);
			}
		} else if (ratesUiFocused) {
			// SUBMENU 3 (FOCUSED ON PASTE BF CLI RATES): INTERACTIVE CLIPBOARD RATES BOARD
			fmt(tfRightTitle, fHeadBold, 40, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true;
			tfRightTitle.text = T("PASTE BETAFLIGHT CLI RATES");
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw;
			refit(tfRightTitle, fHeadBold, 40, 28, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;

			fmt(tfRightSub, fHeadMed, 19, COL_WHITE, TextFormatAlign.LEFT, 0.68);
			tfRightSub.visible = true;
			tfRightSub.text = T("COPY BETAFLIGHT 'SET ...' RATE LINES · PRESS CTRL+V OR PASTE · CLICK APPLY");
			tfRightSub.x = px; tfRightSub.y = top + 46; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 19, 15, COL_WHITE, TextFormatAlign.LEFT, 0.68);
			tfRightSub.height = tfRightSub.textHeight + 8;

			// Dark monospace editable pasteboard box
			var bx = px; var by = top + 84.0; var bw = pw; var bh = 252.0;
			var hasLines = ratesUiLines.length > 0;
			var boxHov = ratesUiHover == 4;
			var bCol = ratesUiEditing ? COL_PINK : (ratesUiFbKind == 1 ? COL_GREEN : (ratesUiFbKind == 2 ? COL_RED : (boxHov ? COL_CYAN : COL_WHITE)));
			g.beginFill(0x09070F, ratesUiEditing ? 0.94 : 0.88);
			g.lineStyle(ratesUiEditing ? 2.0 : 1.5, bCol, (ratesUiEditing || hasLines || boxHov) ? 0.78 : 0.22);
			g.drawRoundRect(bx, by, bw, bh, 10, 10);
			g.endFill();
			g.lineStyle();

			tfRatesBoard.visible = true;
			tfRatesBoard.x = bx + 18; tfRatesBoard.y = by + 10;
			tfRatesBoard.width = bw - 36; tfRatesBoard.height = bh - 16;
			var rfmt = new TextFormat(fBody, 16, hasLines ? 0xEEF6FF : COL_WHITE);
			rfmt.leading = -5; // the mod sends up to 11 lines, and all of them have to fit
			var ratesCaret = (ratesUiEditing && (Std.int(flash.Lib.getTimer() / 500) % 2 == 0)) ? "|" : "";
			if (hasLines) {
				tfRatesBoard.text = ratesUiLines.join("\n") + ratesCaret;
				tfRatesBoard.defaultTextFormat = rfmt;
				tfRatesBoard.setTextFormat(rfmt);
				tfRatesBoard.alpha = 0.94;
			} else if (ratesUiEditing) {
				tfRatesBoard.text = ratesCaret != "" ? ratesCaret : " ";
				tfRatesBoard.defaultTextFormat = rfmt;
				tfRatesBoard.setTextFormat(rfmt);
				tfRatesBoard.alpha = 0.95;
			} else {
				tfRatesBoard.text = T("Click here to type or press Ctrl+V to paste Betaflight CLI rates:\n\nset rates_type = ACTUAL\nset roll_rc_rate = 70\nset pitch_rc_rate = 70\nset yaw_rc_rate = 70\nset roll_srate = 670\nset pitch_srate = 670\nset yaw_srate = 670");
				tfRatesBoard.defaultTextFormat = rfmt;
				tfRatesBoard.setTextFormat(rfmt);
				tfRatesBoard.alpha = 0.42;
			}

			// Status / validation prompt banner
			var sy = top + 348.0; var sh = 48.0;
			var sBg = ratesUiFbKind == 1 ? 0x103324 : (ratesUiFbKind == 2 ? 0x3A1219 : 0x14111E);
			var sBorder = ratesUiFbKind == 1 ? COL_GREEN : (ratesUiFbKind == 2 ? COL_RED : COL_WHITE);
			var sTextCol = ratesUiFbKind == 1 ? COL_GREEN : (ratesUiFbKind == 2 ? 0xFF8A9A : COL_WHITE);
			g.beginFill(sBg, 0.88);
			g.lineStyle(1.2, sBorder, ratesUiFbKind == 0 ? 0.16 : 0.72);
			g.drawRoundRect(bx, sy, bw, sh, 8, 8);
			g.endFill();
			g.lineStyle();

			tfRatesStatus.visible = true;
			var statusMsg = ratesUiFb != ""
				? ((ratesUiFbKind == 1 ? "OK  ·  " : (ratesUiFbKind == 2 ? "!  ·  " : "")) + up(T(ratesUiFb)))
				: T("READY  ·  PRESS CTRL+V OR CLICK PASTE TO LOAD FROM CLIPBOARD");
			tfRatesStatus.text = statusMsg;
			tfRatesStatus.x = bx + 16; tfRatesStatus.width = bw - 32;
			fitText(tfRatesStatus, fHeadSemi, 18, 13, sTextCol, TextFormatAlign.LEFT, ratesUiFbKind == 0 ? 0.72 : 1.0);
			centerTf(tfRatesStatus, sy, sh);

			// 3 action buttons: PASTE (CTRL+V) | APPLY RATES | CLEAR
			var btnY = top + 412.0; var btnH = 44.0;
			var btnX = [px, px + 238.0, px + 508.0];
			var btnW = [226.0, 258.0, 147.0];
			var btnLbl = [T("PASTE (CTRL+V)"), T("APPLY RATES"), T("CLEAR")];
			for (k in 0...3) {
				var hov = ratesUiHover == (k + 1);
				var isApply = k == 1;
				var applyReady = isApply && ratesUiValid > 0;
				if (applyReady || (isApply && hov)) {
					gradFill(g, COL_PINK, COL_ORANGE, hov ? 1.0 : 0.90, hov ? 1.0 : 0.90, btnX[k], btnY, btnW[k], btnH);
					g.lineStyle(1.5, COL_WHITE, hov ? 0.85 : 0.35);
				} else {
					g.beginFill(COL_WHITE, hov ? 0.22 : 0.10);
					g.lineStyle(1.2, COL_WHITE, hov ? 0.75 : 0.22);
				}
				g.drawRoundRect(btnX[k], btnY, btnW[k], btnH, 8, 8);
				g.endFill();
				g.lineStyle();

				tfRatesBtns[k].visible = true;
				tfRatesBtns[k].text = btnLbl[k];
				tfRatesBtns[k].x = btnX[k] + 8; tfRatesBtns[k].width = btnW[k] - 16;
				fitText(tfRatesBtns[k], fHeadBold, 19, 14, COL_WHITE, TextFormatAlign.CENTER, (isApply && !applyReady && !hov) ? 0.52 : 1.0);
				centerTf(tfRatesBtns[k], btnY, btnH);
			}
		} else if (hotkeysUiFocused) {
			// SUBMENU 3 (HOTKEYS): DIRECT RIGHT-PANE QUICK-ACTION HOTKEYS EDITOR
			tfRightTitle.visible = true;
			tfRightTitle.text = T("QUICK-ACTION HOTKEYS");
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw - 310.0;
			fitText(tfRightTitle, fHeadBold, 38, 28, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;

			// Top-right quick preset chips: F-KEYS (hover 10) / NUMBERS (hover 11) / CUSTOM (indicator)
			var fkActive = hotkeysUiPreset == "F-Keys";
			var numActive = hotkeysUiPreset == "Numbers";
			var cusActive = hotkeysUiPreset == "Custom";
			var chipDefs = [
				{ x: px + pw - 298.0, w: 90.0, lbl: T("F-KEYS"), act: fkActive, hov: hotkeysHover == 10, tf: tfRadMeta[5] },
				{ x: px + pw - 200.0, w: 100.0, lbl: T("NUMBERS"), act: numActive, hov: hotkeysHover == 11, tf: tfRadMeta[6] },
				{ x: px + pw - 92.0, w: 92.0, lbl: T("CUSTOM"), act: cusActive, hov: false, tf: tfRadMeta[7] },
			];
			for (cd in chipDefs) {
				if (cd.act) {
					gradFill(g, COL_PINK, COL_ORANGE, 1.0, 1.0, cd.x, top, cd.w, 38.0);
					g.lineStyle(1.2, COL_WHITE, cd.hov ? 0.85 : 0.35);
				} else {
					g.beginFill(COL_WHITE, cd.hov ? 0.22 : 0.10);
					g.lineStyle(1.0, COL_WHITE, cd.hov ? 0.65 : 0.22);
				}
				g.drawRoundRect(cd.x, top, cd.w, 38.0, 7, 7);
				g.endFill();
				g.lineStyle();
				cd.tf.visible = true;
				cd.tf.text = cd.lbl;
				fmt(cd.tf, fHeadBold, 16, COL_WHITE, TextFormatAlign.CENTER, cd.act || cd.hov ? 1.0 : 0.72);
				cd.tf.x = cd.x; cd.tf.width = cd.w;
				refit(cd.tf, fHeadBold, 16, 12, COL_WHITE, TextFormatAlign.CENTER, cd.act || cd.hov ? 1.0 : 0.72);
				centerTf(cd.tf, top, 38.0);
			}

			fmt(tfRightSub, fHeadMed, 19, hotkeysWaitIdx >= 0 ? COL_AMBER : (hotkeysSaved ? COL_TEAL : COL_WHITE), TextFormatAlign.LEFT, hotkeysWaitIdx >= 0 || hotkeysSaved ? 0.96 : 0.68);
			tfRightSub.visible = true;
			tfRightSub.text = hotkeysWaitIdx >= 0
				? T("PRESS ANY KEY TO BIND SELECTED ACTION  ·  ESC OR CLICK TO CANCEL")
				: (hotkeysSaved
					? T("HOTKEYS SAVED TO HOTKEYS.TXT")
					: (hotkeysDirty
						? T("UNSAVED CHANGES  ·  CLICK SAVE BELOW TO APPLY")
						: T("CLICK ANY ROW TO REBIND  ·  RIGHT-CLICK SLOT FOR F-KEY DEFAULT")));
			tfRightSub.x = px; tfRightSub.y = top + 46; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 19, 15, hotkeysWaitIdx >= 0 ? COL_AMBER : (hotkeysSaved ? COL_TEAL : COL_WHITE), TextFormatAlign.LEFT, hotkeysWaitIdx >= 0 || hotkeysSaved ? 0.96 : 0.68);
			tfRightSub.height = tfRightSub.textHeight + 8;

			var hkNames = [
				T("FLY / PARK DRONE"),
				T("FLIP / SAVE SPOT"),
				T("OUTSIDE / LOS VIEW"),
				T("RETURN TO HOME (RTH)"),
				T("MOD MENU")
			];
			var hkDescs = [
				T("TAP TO FLY OR PARK  ·  HOLD 0.6S FOR FRESH DRONE"),
				T("IN FLIGHT: FLIP UPRIGHT  ·  ON FOOT / MAP (HOLD): SAVE SPOT"),
				T("TAP FOR OUTSIDE VIEW  ·  HOLD FOR TRACKING LOS"),
				T("IN FLIGHT: ENGAGE AUTO-RETURN TO PILOT"),
				T("OPEN OR CLOSE THIS IN-GAME SETTINGS OVERLAY")
			];
			var cy = top + 86.0;
			var ch = 54.0;
			var cgap = 8.0;
			for (k in 0...5) {
				var waiting = hotkeysWaitIdx == k;
				var waitLocked = waiting && hotkeysLocked;
				var hovCard = hotkeysHover == (k + 1);
				g.beginFill(waitLocked ? 0x3A1018 : (waiting ? 0x3B2308 : (hovCard ? 0x281422 : 0x0B0910)), waiting ? 0.92 : (hovCard ? 0.88 : 0.66));
				g.lineStyle(waiting || hovCard ? 1.5 : 1.0, waitLocked ? COL_RED : (waiting ? COL_AMBER : (hovCard ? COL_PINK : COL_WHITE)), waiting || hovCard ? 0.90 : 0.14);
				g.drawRoundRect(px, cy, pw, ch, 9, 9);
				g.endFill();
				g.lineStyle();

				tfRadRaw[k].visible = true;
				tfRadRaw[k].text = hkNames[k];
				fmt(tfRadRaw[k], fHeadSemi, 21, waitLocked ? 0xFF7B85 : (waiting ? COL_AMBER : COL_WHITE), TextFormatAlign.LEFT, 0.96);
				tfRadRaw[k].x = px + 18; tfRadRaw[k].y = cy + 5; tfRadRaw[k].width = pw - 180;
				refit(tfRadRaw[k], fHeadSemi, 21, 17, waitLocked ? 0xFF7B85 : (waiting ? COL_AMBER : COL_WHITE), TextFormatAlign.LEFT, 0.96); tfRadRaw[k].height = tfRadRaw[k].textHeight + 6;

				tfSumLeft[k].visible = true;
				tfSumLeft[k].text = waitLocked ? T("CANNOT BIND MENU / DIRECTIONAL KEYS (WASD, ARROWS, Q/E, TAB)") : hkDescs[k];
				fmt(tfSumLeft[k], fHeadMed, 14, waitLocked ? 0xFF9EA6 : COL_WHITE, TextFormatAlign.LEFT, waitLocked ? 0.95 : 0.58);
				tfSumLeft[k].x = px + 18; tfSumLeft[k].y = cy + 30; tfSumLeft[k].width = pw - 180;
				refit(tfSumLeft[k], fHeadMed, 14, 12, waitLocked ? 0xFF9EA6 : COL_WHITE, TextFormatAlign.LEFT, waitLocked ? 0.95 : 0.58); tfSumLeft[k].height = tfSumLeft[k].textHeight + 4;

				var keyTxt = waitLocked ? T("KEY RESERVED") : (waiting ? T("PRESS KEY...") : up(k < hotkeysKeys.length ? hotkeysKeys[k] : "?"));
				tfRadMeta[k].visible = true;
				tfRadMeta[k].text = keyTxt;
				fmt(tfRadMeta[k], fHeadBold, 18, waitLocked ? COL_WHITE : (waiting ? 0x1A1204 : 0x14171F), TextFormatAlign.CENTER, 1.0);
				var kw = Math.max(66.0, tfRadMeta[k].textWidth + 24.0);
				var kh = 32.0;
				var kx = px + pw - kw - 14.0;
				var ky = cy + (ch - kh) * 0.5;
				if (waitLocked) {
					g.beginFill(COL_RED, 1.0);
				} else if (waiting) {
					g.beginFill(COL_AMBER, 1.0);
				} else if (hovCard) {
					gradFill(g, COL_PINK, COL_ORANGE, 1.0, 1.0, kx, ky, kw, kh);
					fmt(tfRadMeta[k], fHeadBold, 18, COL_WHITE, TextFormatAlign.CENTER, 1.0);
				} else {
					g.beginFill(0xF2F4F8, 0.94);
				}
				g.drawRoundRect(kx, ky, kw, kh, 6, 6);
				g.endFill();
				tfRadMeta[k].x = kx; tfRadMeta[k].width = kw;
				centerTf(tfRadMeta[k], ky, kh);

				cy += ch + cgap;
			}

			// Bottom action bar: SAVE HOTKEYS / RESET F-KEYS
			var btnY = top + 410.0;
			var btnH = 48.0;
			var saveW = 391.0;
			var rstX = px + 403.0;
			var rstW = pw - 403.0;
			var hovSave = hotkeysHover == 20;
			var hovRst = hotkeysHover == 21;
			if (hotkeysSaved) {
				g.beginFill(COL_GREEN, hovSave ? 0.95 : 0.85);
				g.lineStyle(1.4, COL_WHITE, 0.65);
			} else if (hotkeysDirty) {
				gradFill(g, COL_PINK, COL_ORANGE, hovSave ? 1.0 : 0.92, hovSave ? 1.0 : 0.92, px, btnY, saveW, btnH);
				g.lineStyle(1.5, COL_WHITE, hovSave ? 0.85 : 0.35);
			} else {
				g.beginFill(COL_WHITE, hovSave ? 0.18 : 0.08);
				g.lineStyle(1.2, COL_WHITE, hovSave ? 0.55 : 0.18);
			}
			g.drawRoundRect(px, btnY, saveW, btnH, 8, 8);
			g.endFill();
			g.lineStyle();
			tfRatesBtns[0].visible = true;
			tfRatesBtns[0].text = hotkeysSaved ? T("SAVED!") : T("SAVE");
			tfRatesBtns[0].x = px + 10; tfRatesBtns[0].width = saveW - 20;
			fitText(tfRatesBtns[0], fHeadBold, 20, 15, hotkeysSaved ? 0x0B1510 : COL_WHITE, TextFormatAlign.CENTER, (hotkeysDirty || hotkeysSaved || hovSave) ? 1.0 : 0.58);
			centerTf(tfRatesBtns[0], btnY, btnH);

			g.beginFill(COL_WHITE, hovRst ? 0.22 : 0.10);
			g.lineStyle(1.2, COL_WHITE, hovRst ? 0.75 : 0.22);
			g.drawRoundRect(rstX, btnY, rstW, btnH, 8, 8);
			g.endFill();
			g.lineStyle();
			tfRatesBtns[1].visible = true;
			tfRatesBtns[1].text = T("DEFAULT");
			tfRatesBtns[1].x = rstX + 10; tfRatesBtns[1].width = rstW - 20;
			fitText(tfRatesBtns[1], fHeadBold, 20, 15, COL_WHITE, TextFormatAlign.CENTER, hovRst ? 0.96 : 0.80);
			centerTf(tfRatesBtns[1], btnY, btnH);
		} else {
			// SUBMENU 3: ADVANCED RAW HID & DIAGNOSTICS
			fmt(tfRightTitle, fHeadBold, 42, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.visible = true;
			tfRightTitle.text = up(radioConn ? T("   RAW HID DIAGNOSTICS") : "   " + T("No radio"));
			tfRightTitle.x = px; tfRightTitle.y = top; tfRightTitle.width = pw;
			refit(tfRightTitle, fHeadBold, 42, 29, COL_WHITE, TextFormatAlign.LEFT);
			tfRightTitle.height = tfRightTitle.textHeight + 10;
			var dotY3 = tfRightTitle.y + 4.0 + tfRightTitle.textHeight * 0.52;
			g.beginFill(radioConn ? COL_GREEN : COL_RED, 1.0);
			g.drawCircle(px + 9, dotY3, 6);
			g.endFill();

			fmt(tfRightSub, fHeadMed, 21, COL_WHITE, TextFormatAlign.LEFT, 0.65);
			tfRightSub.visible = true;
			tfRightSub.text = radioConn
				? (up(T(radioName)) + " · " + radRawCnt + T(" AXES · ") + radBtnCnt + T(" BTNS · DZ ") + radDzPct + "%")
				: T("PLUG IN DJI RC3 OR EDGETX RADIO OVER USB");
			tfRightSub.x = px; tfRightSub.y = top + 48; tfRightSub.width = pw;
			refit(tfRightSub, fHeadMed, 21, 15, COL_WHITE, TextFormatAlign.LEFT, 0.65);
			tfRightSub.height = tfRightSub.textHeight + 8;

			var ay = top + 88.0;
			var roleName = function(ax:Int):String {
				if (radStickAxes[0] == ax) return "ROLL";
				if (radStickAxes[1] == ax) return "PITCH";
				if (radStickAxes[2] == ax) return "THR";
				if (radStickAxes[3] == ax) return "YAW";
				if (radGimbalInfo[5] > 0 && (ax == 4 || ax == 5)) return "TRIGGER";
				if (radGimbalInfo[0] == ax) return "GIMBAL";
				return T("RAW");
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
					g.beginFill(driftWarn ? COL_AMBER : COL_CYAN, 0.92);
					g.drawRoundRect(Math.min(px0, px1), ay + 10, Math.max(3.0, Math.abs(px1 - px0)), 10, 4, 4);
					g.endFill();
				}
				tfRadRaw[i].visible = true;
				tfRadRaw[i].text = axisName(i) + " · " + T(role);
				fmt(tfRadRaw[i], fHeadSemi, 18, driftWarn ? COL_AMBER : COL_WHITE, TextFormatAlign.LEFT, activeAx ? 0.92 : 0.35);
				tfRadRaw[i].x = px; tfRadRaw[i].y = ay; tfRadRaw[i].width = 142;
				refit(tfRadRaw[i], fHeadSemi, 18, 14, driftWarn ? COL_AMBER : COL_WHITE, TextFormatAlign.LEFT, activeAx ? 0.92 : 0.35); tfRadRaw[i].height = tfRadRaw[i].textHeight + 6;

				fmt(tfRadMeta[i], fHeadSemi, 18, driftWarn ? COL_AMBER : COL_WHITE, TextFormatAlign.RIGHT, activeAx ? 0.95 : 0.35);
				tfRadMeta[i].visible = true;
				tfRadMeta[i].text = activeAx ? (Math.round(v * 100) / 100.0 + (driftWarn ? " !" : "")) : "--";
				tfRadMeta[i].x = px + pw - 70; tfRadMeta[i].y = ay; tfRadMeta[i].width = 70; tfRadMeta[i].height = tfRadMeta[i].textHeight + 6;
				ay += 36.0;
			}

			fmt(tfRightNote, fHeadMed, 20, radStatusMsg != "" ? COL_TEAL : COL_WHITE, TextFormatAlign.LEFT, 0.78);
			tfRightNote.visible = true;
			var gTxt = radGimbalInfo[0] >= 0 ? (axisName(radGimbalInfo[0]) + T(radGimbalInfo[2] == 1 ? " SLIDER" : " SCROLL")) : T("UNBOUND");
			tfRightNote.text = (radGimbalInfo[5] > 0 ? "" : T("GIMBAL DIAL: ") + gTxt) + (radStatusMsg != "" ? ("   ·   CLI: " + up(T(radStatusMsg))) : "");
			tfRightNote.x = px; tfRightNote.y = ay + 16; tfRightNote.width = pw;
			refit(tfRightNote, fHeadMed, 20, 15, radStatusMsg != "" ? COL_TEAL : COL_WHITE, TextFormatAlign.LEFT, 0.78);
			tfRightNote.height = tfRightNote.textHeight + 8;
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

		heroBaseY = baseCy;
		if (heroImgUrl != "" && heroImgUrl != loadedHeroUrl) {
			heroLoader.mask = null;
			if (heroLoader.parent == heroWrap) heroWrap.removeChild(heroLoader);
			try { heroLoader.unload(); } catch (_:Dynamic) {}
			heroLoader = new Loader();
			heroWrap.addChildAt(heroLoader, 0);
			heroLoader.mask = heroMask;
			loadedHeroUrl = heroImgUrl;
			try {
				heroLoader.load(new URLRequest(heroImgUrl));
			} catch (_:Dynamic) {}
		}
		if (loadedHeroUrl != "") {
			var idx = Std.int(heroPhase) % 24;
			heroLoader.x = -(idx % 6) * 500.0;
			heroLoader.y = -Std.int(idx / 6) * 350.0;
			heroWrap.scaleX = 0.992;
			heroWrap.scaleY = 0.992;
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
		// A new release is said here, on every tab
		tfFootLeft.text = newVer != "" ? newVer + T(" IS OUT: SEE ABOUT") : "LEONIDAFPV // " + verStr;
		fmt(tfFootLeft, fHeadMed, 22, newVer != "" ? COL_CYAN : COL_WHITE, TextFormatAlign.LEFT, newVer != "" ? 1.0 : 0.75);
		tfFootLeft.x = fx + 4; tfFootLeft.width = 400;
		refit(tfFootLeft, fHeadMed, 22, 16, newVer != "" ? COL_CYAN : COL_WHITE, TextFormatAlign.LEFT, newVer != "" ? 1.0 : 0.75);
		centerTf(tfFootLeft, fy, barH);

		var closeLbl = aboutOpen ? T("BACK") : T("CLOSE");
		// kind: "xb_a", "xb_b", "ps_x", "ps_o", "dpad", "ps_dpad", "pair_tag", "kb", "kb_pair", "kb_lr"
		var kinds:Array<String>;
		var keyTxts:Array<String>;
		var keyTxts2:Array<String>;
		var lblTxts:Array<String>;
		if (inputDev == "xbox") {
			kinds = ["xb_a", "dpad", "pair_tag", "xb_b"];
			keyTxts = ["A", "", "LB", "B"];
			keyTxts2 = ["", "", "RB", ""];
			lblTxts = [T("SELECT"), T("CHANGE"), T("TABS"), closeLbl];
		} else if (inputDev == "ps") {
			kinds = ["ps_x", "ps_dpad", "pair_tag", "ps_o"];
			keyTxts = ["", "", "L1", ""];
			keyTxts2 = ["", "", "R1", ""];
			lblTxts = [T("SELECT"), T("CHANGE"), T("TABS"), closeLbl];
		} else if (!aboutOpen && tabIdx == 4) {
			kinds = ["kb", "kb_pair", "kb_pair", "kb"];
			keyTxts = ["ENTER", radCalStage > 0 ? "L" : "[", "Q", up(menuKeyLbl)];
			keyTxts2 = ["", radCalStage > 0 ? "R" : "]", "E", ""];
			lblTxts = [T("SELECT"), radCalStage > 0 ? T("STEP") : T("SUBMENU"), T("TABS"), closeLbl];
		} else {
			kinds = ["kb", "kb_lr", "kb_pair", "kb"];
			keyTxts = ["ENTER", "", "Q", up(menuKeyLbl)];
			keyTxts2 = ["", "", "E", ""];
			lblTxts = [T("SELECT"), T("CHANGE"), T("TABS"), closeLbl];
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
