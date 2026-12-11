import React from "react";
import { Composition } from "remotion";
import { LumpurLapindoStory } from "./compositions/LumpurLapindoStory";
import { SketchExplainerReel } from "./compositions/SketchExplainerReel";
import { KineticStudio16x9 } from "./compositions/KineticStudio16x9";
import lapindoCues from "./data/lapindo-cues.json";
import voiceoverCues from "./data/voiceover-cues.json";

export const RemotionRoot: React.FC = () => {
  return (
    <>
      <Composition
        id="LumpurLapindoStory"
        component={LumpurLapindoStory}
        durationInFrames={lapindoCues.durationInFrames}
        fps={lapindoCues.fps}
        width={1080}
        height={1920}
        defaultProps={{
          bgmVolume: 0.34,
          sfxVolume: 0.65,
        }}
      />
      <Composition
        id="SketchExplainerReel"
        component={SketchExplainerReel}
        durationInFrames={voiceoverCues.recommendedDurationInFrames}
        fps={voiceoverCues.fps}
        width={1080}
        height={1920}
        defaultProps={{
          title: "BIKIN VIDEO PAKAI AI",
          subtitle: "Voiceover Natural • 100% Native Code",
          ctaText: "Yuk, Cobain Konsep Videomu!",
        }}
      />
      <Composition
        id="KineticStudio16x9"
        component={KineticStudio16x9}
        durationInFrames={240}
        fps={30}
        width={1920}
        height={1080}
        defaultProps={{
          eyebrow: "REMOTION STUDIO • 16:9 HD",
          headline: "Motion Graphics Otomatis",
          tagline: "Edit teks, grafik, warna & animasi langsung dari prompt.",
        }}
      />
    </>
  );
};
