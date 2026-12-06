"""Явная карта соответствий классов декомпиляции и реализации порта.

status:
  ported      — поведение перенесено (Rust/данные)
  equivalent  — движковый/презентационный хелпер, заменён функцией порта (where)
  dead        — мёртвый код (нет ссылок)
  out_of_scope— сторонний плагин/платформа/тест/демо (reason обязателен)
  todo        — не разобран
"""
import json
import os

STATUS = {
    "AchievementData": ("equivalent", "src/game.rs achievements, src/save.rs"),
    "AlphaLevel": ("equivalent", "src/neta.rs tuples, src/events.rs"),
    "AlphaTypeToData": ("equivalent", "data/neta.json, src/neta.rs"),
    "AlphaTypeToDataAsset": ("equivalent", "data/neta.json, src/neta.rs"),
    "AppTypeToDataAsset": ("equivalent", "data/apps.json, src/windows.rs"),
    "BetaTypeToData": ("equivalent", "data/neta.rs + src/neta.rs"),
    "BetaTypeToDataAsset": ("equivalent", "data/neta.rs + src/neta.rs"),
    "AnimationCategoryItem": ("equivalent", "src/scene.rs ManualView, data/manual_anims.json"),
    "AnimationCategoryVO": ("equivalent", "data/manual_anims.json"),
    "AnimationItem": ("equivalent", "src/scene.rs ManualView"),
    "AnimationKeyItem": ("equivalent", "data/manual_anims.json, src/scene.rs ManualView"),
    "App_LoadData": ("equivalent", "src/scene.rs LoadView, src/bin/desktop.rs LoadData"),
    "ActionTextSetter": ("equivalent", "src/scene.rs localize_action_labels"),
    "BlurWatchingSp": ("ported", "src/game.rs get_hinted_chip -> webcam randomize"),
    "BonusComponent": ("ported", "src/scene.rs/desktop bonus rows"),
    "BonusComponent2D": ("ported", "src/scene.rs/desktop bonus rows"),
    "Button2D": ("equivalent", "src/scene.rs collect_window/action hits"),
    "ChachedWindowObject": ("equivalent", "src/windows.rs windows list"),
    "ChachedWindowParent": ("equivalent", "src/windows.rs windows list"),
    "ChachedWindowStore": ("equivalent", "src/windows.rs windows list"),
    "ChanceEffect": ("equivalent", "src/scene.rs chance_effect"),
    "ChipGetCover": ("ported", "src/scene.rs/desktop ChipGet overlay"),
    "CommandButton": ("equivalent", "src/scene.rs action buttons/hits"),
    "DayBaketter": ("ported", "src/scene.rs horror text bake"),
    "DieMovable": ("ported", "src/bin/desktop.rs random_window_position"),
    "EndingHappyUraUra": ("ported", "src/scene.rs/desktop Uratter screen"),
    "EndingShortcutInputManager": ("equivalent", "src/bin/desktop.rs omake click/keys"),
    "EndingUraUraFollowers": ("ported", "src/scene.rs/desktop Uratter screen"),
    "EndingUraUraTweets": ("ported", "src/scene.rs/desktop Uratter screen"),
    "EventTekitouhenji": ("ported", "src/game.rs/desktop JINE auto replies"),
    "Event_ClickSe": ("equivalent", "src/bin/desktop.rs UI click sounds (SE_poko)"),
    "Fader2D": ("equivalent", "src/scene.rs canvas_group alpha, draw_items"),
    "FollowerDiffComponent": ("ported", "src/scene.rs/desktop follower diff"),
    "FollowerDiffComponent2D": ("ported", "src/scene.rs/desktop follower diff"),
    "HakkyoDialog": ("ported", "src/scene.rs/desktop Hakkyo window"),
    "HorizontalGridLayout2D": ("equivalent", "src/scene.rs layout_slots/grid"),
    "JineStampView": ("ported", "src/bin/desktop.rs JINE stamp send"),
    "JineWrapper": ("equivalent", "src/scene.rs jine_items, src/bin/desktop.rs"),
    "KusoRepView": ("equivalent", "src/scene.rs poke reply items"),
    "LanguageFontChangerLegacy": ("equivalent", "src/bin/desktop.rs apply_font"),
    "LoadLiveViewData": ("equivalent", "data/live_scenarios.json, src/live.rs"),
    "LoadNetaData": ("equivalent", "data/neta.json, src/neta.rs"),
    "LoadPictures": ("equivalent", "data/pictures.json, src/scene.rs picture_list"),
    "LoadWebcamData": ("equivalent", "data/prefabs.json clips, src/webcam.rs"),
    "LoginShortcutInputManager": ("equivalent", "src/bin/desktop.rs boot keyboard/click"),
    "LoveMovable": ("ported", "src/scene.rs/desktop TaskManager status"),
    "MainStatusDiffComponent": ("equivalent", "src/bin/desktop.rs action_tooltip"),
    "MainStatusDiffComponent2D": ("equivalent", "src/bin/desktop.rs action_tooltip"),
    "MetaCanvas": ("ported", "src/bin/desktop.rs Meta ending buttons"),
    "MusicTitle": ("equivalent", "data/sounds.json titles, src/audio.rs"),
    "NeedyGirlAnimatorBehavior": ("equivalent", "src/webcam.rs clips"),
    "NetView": ("equivalent", "src/scene.rs keijiban_items, src/bin/desktop.rs Internet"),
    "NgoEx_Temp": ("equivalent", "src/game.rs/scene.rs helpers (KusoRep/Odekake)"),
    "OrderInLayerSync": ("equivalent", "src/scene.rs draw order"),
    "PienTorialTooltip2D": ("equivalent", "src/bin/desktop.rs tooltips/tutorial"),
    "Poem": ("ported", "src/bin/desktop.rs Poem overlay"),
    "PoketerPaging": ("equivalent", "src/scene.rs poke paging 50->+10"),
    "PoketterView": ("equivalent", "src/scene.rs PokeView"),
    "PreLoadLayoutElement2D": ("equivalent", "src/scene.rs layout/auto_text_height"),
    "PrefabFolder": ("equivalent", "data/prefabs.json"),
    "RectHightSyncTextMeshPro": ("equivalent", "src/scene.rs auto_text_height"),
    "RectSizeSyncBoxCollider2D": ("equivalent", "src/scene.rs rects/hit areas"),
    "RectSizeSyncSpriteRendererFullStretch": ("equivalent", "src/scene.rs fill/solid rendering"),
    "RectSizeSyncSpriteRendererSizeExtensions": ("equivalent", "src/scene.rs sprite rect layout"),
    "RectSizeSyncVerticalLayoutd2D": ("equivalent", "src/scene.rs layout_slots"),
    "ResourceLocal": ("equivalent", "data/pictures.json, src/scene.rs picture_list"),
    "ResultCover": ("ported", "src/scene.rs/desktop Result cover"),
    "ScrollableInputField": ("equivalent", "src/bin/desktop.rs JINE/Login input"),
    "ScrolllOverHungObject": ("equivalent", "src/bin/desktop.rs draw_viewer overhang"),
    "SettingData": ("equivalent", "src/settings.rs"),
    "ShaderAudioFader": ("equivalent", "src/audio.rs volume/fade approximation"),
    "ShortcutParent": ("equivalent", "src/scene.rs shortcuts layout"),
    "SingletonMonoBehaviour": ("equivalent", "Rust ownership/no global singletons"),
    "SliderHelper": ("equivalent", "src/scene.rs slider overrides"),
    "SliderManager": ("equivalent", "src/scene.rs graph/status sliders"),
    "SlotData": ("equivalent", "src/save.rs Slots"),
    "SpriteRenderersFader": ("equivalent", "src/scene.rs alpha/canvas_group"),
    "SpriteStencilSetter": ("equivalent", "src/scene.rs winclip/stencil masks"),
    "StatusDiffComponent": ("equivalent", "src/bin/desktop.rs action_tooltip"),
    "StatusDiffComponent2D": ("equivalent", "src/bin/desktop.rs action_tooltip"),
    "StatusTypeToData": ("equivalent", "src/status.rs"),
    "StatusTypeToDataAsset": ("equivalent", "src/status.rs"),
    "TMPStencilSetter": ("equivalent", "src/scene.rs winclip/TMP clip"),
    "TMPTextsFader": ("equivalent", "src/scene.rs canvas_group alpha"),
    "TargetAudio": ("equivalent", "src/audio.rs BGM/SE targets"),
    "TaskButton": ("equivalent", "src/bin/desktop.rs taskbar buttons"),
    "TaskbarManager": ("equivalent", "src/bin/desktop.rs taskbar"),
    "Tooltip2D": ("equivalent", "src/bin/desktop.rs tooltips/action_tooltip"),
    "UpdateTaiki": ("equivalent", "src/bin/desktop.rs stream HaisinDetail"),
    "VaporWaveAnimator_netshut": ("ported", "src/bin/desktop.rs NetShut effect"),
    "VersionText": ("equivalent", "src/bin/desktop.rs boot version/logo"),
    "Window2DStorage": ("equivalent", "src/windows.rs"),
    "WindowCover2D": ("equivalent", "src/scene.rs WindowCover/clip"),
    "WindowManager_boot": ("equivalent", "src/bin/desktop.rs boot stages"),
    "Window_Compact": ("equivalent", "src/windows.rs compact/minify"),
    "Window_NoInteractive": ("equivalent", "src/windows.rs interactive flag"),
    "WristcutPresenter": ("equivalent", "src/bin/desktop.rs wristcut view"),
    "noisetex": ("equivalent", "src/daypass.rs noise/postfx"),
    "sayonalastDialog": ("ported", "src/scene.rs/desktop LastEnd dialog"),
    "DemoAnimationKeyItem": ("out_of_scope", "", "demo-сцена, в игре не используется"),
    "DemoCategoryItem": ("out_of_scope", "", "demo-сцена, в игре не используется"),
}


def main():
    out = {}
    if os.path.exists("data/compat_map.json"):
        out = json.load(open("data/compat_map.json", encoding="utf-8"))
    for k, (st, where, *reason) in STATUS.items():
        out[k] = {"status": st}
        if where:
            out[k]["where"] = where
        if reason:
            out[k]["reason"] = reason[0]
    json.dump(out, open("data/compat_map.json", "w"), ensure_ascii=False, indent=1)
    print("compat_map entries:", len(out))


if __name__ == "__main__":
    main()
