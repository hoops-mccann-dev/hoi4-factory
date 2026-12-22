# Trailer and video standard

Every trailer, promo and tutorial video for the maintainer's tools follows this page. It collects the maintainer's standing answers (D-62, D-189, D-194, D-195), so no video agent has to ask them again. A brief points here instead of retyping them. When the maintainer answers a new video question, add the answer here in the same session.

## Structure

- About 3 to 4 minutes in two acts, with one design language and one musical arc.
- Act 1 runs 60 to 90 s. It is fast and music-driven, with captions only and cuts and graphic hits on the beat. It opens with a hook in the first 3 s, then shows the product's strengths.
- A deliberate turn follows (a breakdown, a tempo drop or a title beat).
- Act 2 runs about 2 minutes. It is slower, and a voice-over explains how the tool works and what it does. The end card gives the repository address.
- Act 1 also works alone. It feeds a 30 to 45 s vertical short (9:16), inline clips for Reddit and Discord, and a loopable README clip a few seconds long.
- The feel is high-budget, with impressive motion graphics synced to the music's beat, but slow enough to follow. A plain cut of renders is not a trailer.

## Motion graphics

Restrained, modern and legible over busy footage: one typeface family, a small colour set, kinetic captions, animated callouts on the real UI, lower thirds, and an overlay panel showing what the agent does and why. The panel is composited in the edit from a time-stamped log, never a window over the app during capture. Everything is built by script (HyperFrames on the PC), so every cut re-renders from an edit list.

## Music

- The video agent proposes the music and the maintainer approves it before the final edit. Nothing is final before his yes.
- His taste is electronic, funky, with strong bass. Propose 6 to 8 tracks, each with its licence, source, tempo, length and why it fits. When an earlier video of the same series has an approved track, it is the first option, and the maintainer chose to reuse it for the 3D workflow trailer.
- Use only licences that allow public monetised video, keep a credits file with every asset's licence, and never use the captured app's own music as the soundtrack.
- Master at about -14 LUFS and duck the music under the voice.

## Footage

- Evidence, test results and anything shown to the maintainer as the state of the work are real. A trailer may also show the idealized experience: the best angle, a successful run, or a staged or conceptual sequence of the intended behaviour, so unfinished content does not make it wait (D-244).
- Record a shot once, when its content is ready (D-243). The shot list names for every shot the content, the lane that owns it and the signal that marks it ready. Until then work on the storyboard, music, transitions, titles and sound, and assemble no cut on stand-in footage.
- Write a shoot list before filming: every claimed capability gets a short real capture (what is on screen, the exact prompt or calls, the length, the line it supports).
- Capture the app and its sound in one file, with a clock file that maps recording time to the action log.
- 3D models appear only where the maintainer accepted the model and the clip. They are shown in in-game footage. Earlier in-game captures of accepted models may be reused even when the model's files changed since, so new and older accepted models appear together.
- In-game footage shows each unit's particle effects (fire, smoke, muzzle flashes, glows) and its in-game sound. A capture without them is redone, not shown. The video's own sound design (hits, whooshes, impacts on the cuts) sits on top, under the music.
- A check or tool result shown on screen is the real current output. Never show a pass for a unit that fails the current check.
- Game captures follow the [game runs](GAME-RUNS.md) page and each mod's own CLAUDE.md or AGENTS.md.

## Text and provider wording

- Captions are short, plain and confident. Numbers come only from measured results. Features are shown as working, without "in development" marks, and long experimental footage is labelled experimental.
- A trademark and affiliation line goes on the end card and in descriptions where a third party's product appears.
- 3D models are shown as made with the 3D workflow. Tripo is named as the recommended provider, no provider is named per model, and the video never says Tripo made every model. Meshy is a supported provider too (D-196).
- The 3D trailer's end card says that viewers get benefits by signing up to Tripo through the maintainer's referral link, with a readable short form and the invite code WZ7AIS. The full link (in `docs/3d-resources.md` of the kit) goes in the Reddit post body and the YouTube description.

## Voice

The maintainer's Gemini voice for Act 2 and narrated cuts, from his own key in a private secrets file, never printed or logged. Act 1 has no voice. The voice never speaks the abbreviation "HOI4": a spoken line says "Hearts of Iron Four", while on-screen text and captions keep the written name. The key is kept on the Mac for the videos the maintainer named, so a new video asks him before its voice is generated, and its first cut ships with the lines as subtitles, marked voice pending. Offer 2 or 3 takes, and mark the video as containing a synthetic voice where the platform asks.

## Deliverables

- The video files, 3 title options with one recommended, a full description (what it is, the link, how to try it, credits per licence, chapters to the second, the experimental note where it applies), tags, a pinned comment, and `.srt` captions for the voice and the on-screen text.
- Thumbnails of two kinds, labelled: some composed by script from real frames and the project's own graphics, and about 3 image-generated key art pieces with the title added by script. Generated images are art: never a fake screenshot or result, no real people, no third-party logos.
- A POSTS file with a Reddit post (2 titles and a plain, specific body covering what works today, what is experimental, how to try it and an invitation for feedback), a shorter variant, a Discord announcement, a release paragraph and a README caption.
- An edit list and a REVIEW file listing each output, its length and contents, open choices, and what more time would improve.

## Delivery and tidying

- The final video and every deliverable go in the maintainer's video library, in their own clearly named folder that follows the library's `Start here.md` and `Video index.md`. Add a row to both. Working files stay in the library's working-files area.
- The maintainer approves the music first, then the cuts. The coordinator posts the final render in the maintainer's chat. The maintainer publishes, and agents upload and post nothing (R-12).
- After delivery, delete the video's own stale material (old revisions, unused renders and plates, scratch stages). List anything else that looks stale, with sizes, for the maintainer, and delete none of it.
- Review a video as motion, not only in stills (D-250). Give the fresh reviewer consecutive full-rate frames of every animated title, interface move and cut on a beat, and measure that each text layer follows its curve from frame to frame. Judge a trailer as a whole beside a professional product launch trailer: the energy of its opening, an edit driven by the music, variety, and no row of presentation cards.
- The maintainer picks a narration voice from samples of one short excerpt before a full narration is made.
- Before anything reaches the maintainer, look at every scene at full size yourself, then have a fresh-context reviewer check it (D-144).

## Lessons from the 3D workflow trailer (2026-11-29)

- Before reusing old game footage, check it with `ffprobe` for a sound track and with a frame grab at each role's peak for its particles. The 2026-10-04 unit captures have no sound, and some attacks hide their muzzle flash at that zoom. Read which particles a unit should fire from its entity `.asset` files first.
- Rerun the kit's current check on every unit a video names before writing the script. Units accepted for their look can fail newer checks, so pick the walkthrough unit from the units that pass today.
- A plain Blender render cannot show a death that burns away with particles. Show such clips only from the game.
- The WSL copy renders at about 3 fps with `llvmpipe`, which is too slow for trailer footage. `GALLIUM_DRIVER=d3d12` boots HOI4 1.20.1.0 to its menu but crashes it when the map loads ("D3D12: Removing Device", `dxgkio_create_allocation` -75), base game included. So trailer takes come from the Windows game in a D-33 window. Prove one take at 30 fps or better with sound before shooting a list.
- Map a track's sections before cutting it. Measure the loudness per bar with `ffmpeg astats` after `aresample` to the source rate, because a chunk size counted at the wrong rate shifts every bar.
- In HyperFrames, a flash or overlay animated with `fromTo` from a visible state shows at that state before its start time. Give such tweens `immediateRender: false` and hide the element in CSS.

## Lessons from the 3D workflow trailer first cut (2026-12-04)

- Old captures without sound get each unit's own game sounds laid in. Read the files each state plays from the mod's entity `.asset` events, place them at the frames the animation plays them, and keep only CC0, public domain or CC BY sounds. A shot whose sounds are CC BY-SA or unsourced is shown as a labelled render instead.
- Chaos Redux keeps its sounds in Git LFS, so a checkout holds pointer files. Read the blob from `.git/lfs/objects/<oid[0:2]>/<oid[2:4]>/<oid>` and check its SHA-256 before using it.
- Measure where each unit is before drawing brackets on it. Cut the unit out with a matte at several moments, keep the part that moves, draw the boxes on the frames and look at them before a render. A fixed box per clip misses units that walk or leap.
- A dark unit on the dark map does not read at thumbnail size. Cut it out with a matte, lift it on its own, lighten the ground behind it and keep the rim soft. Check every option at 320 px wide.
- Keep the step rail, subtitles and placeholder notes outside the scene's camera move, so they stay still while the picture drifts.
- A subtitle leaves about a second after its voice line ends, not at the end of the scene.
- Check the source of every on-screen label against the edit project's `SOURCES.md` before a render. A guessed name or an unverified check result is a fault.
- A gated render can wait for hours in a full slot pool. Ask the coordinator for a reserve and take it with a plain take whose text matches the reserve.
- Have a fresh reviewer look at frames from every bar of both acts. Layout faults such as text over units, units cut by the frame and mid-animation tiles do not show in numeric checks.

## Lessons from the 3D workflow trailer final cut (2026-12-04)

- Round every shot and tile start and length to whole frames in film time. Beat-length clips (0.632 s at 30 fps) that fall between frames hold or double a frame at each cut.
- Old captures can jump the unit to a new spot partway through, and can hold a game window or the bottom panel band beside it. Look at a strip of frames over the whole clip, not one frame. Start after a jump, or use the labelled render.
- Check every weapon shot frame by frame for grip, direction, use and clipping (D-211). Cut a faulty state or unit, never caption it.
- A death tile shows the fall only when it starts where the unit falls. Read each death render as a strip and set its start per unit.
- Animate corner brackets with x and y transforms. Left, top, width and height tweens fail the HyperFrames check. Clamp brackets to the frame.
- Show a kit review sheet by its game-camera cells. Its front-camera cells use a magenta check background, and its debug notes read as a broken render to viewers.
- Build the .srt from cue times rounded to milliseconds on both sides of every comparison, or cues drop out. While the voice speaks, its line is the caption. Leave out on-screen labels that overlap it.
- Say "referral" wherever a referral code or link appears, on screen and in every text.
