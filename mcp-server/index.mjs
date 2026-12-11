import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";
import { spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import net from "node:net";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const DEFAULT_PROJECT_DIR =
  process.env.REMOTION_PROJECT_DIR || path.resolve(__dirname, "..");

function resolveProjectDir(projectDir) {
  return projectDir && projectDir.trim() ? path.resolve(projectDir) : DEFAULT_PROJECT_DIR;
}

function runCommand(cmd, args, cwd, timeoutMs = 180000) {
  return new Promise((resolve) => {
    const child = spawn(cmd, args, {
      cwd,
      shell: true,
      windowsHide: true,
      env: process.env,
    });
    let stdout = "";
    let stderr = "";
    let timedOut = false;

    const timer = setTimeout(() => {
      timedOut = true;
      child.kill();
    }, timeoutMs);

    child.stdout?.on("data", (d) => {
      stdout += d.toString();
    });
    child.stderr?.on("data", (d) => {
      stderr += d.toString();
    });
    child.on("close", (code) => {
      clearTimeout(timer);
      resolve({
        ok: !timedOut && code === 0,
        exitCode: code,
        timedOut,
        stdout: stdout.trim(),
        stderr: stderr.trim(),
      });
    });
    child.on("error", (err) => {
      clearTimeout(timer);
      resolve({
        ok: false,
        exitCode: -1,
        timedOut: false,
        stdout: stdout.trim(),
        stderr: String(err.message || err),
      });
    });
  });
}

function checkPortOpen(port, host = "127.0.0.1") {
  return new Promise((resolve) => {
    const socket = new net.Socket();
    socket.setTimeout(800);
    socket.once("connect", () => {
      socket.destroy();
      resolve(true);
    });
    socket.once("error", () => {
      socket.destroy();
      resolve(false);
    });
    socket.once("timeout", () => {
      socket.destroy();
      resolve(false);
    });
    socket.connect(port, host);
  });
}

function jsonText(obj) {
  return { type: "text", text: JSON.stringify(obj, null, 2) };
}

const server = new McpServer(
  {
    name: "remotion-studio-mcp",
    version: "1.0.0",
  },
  {
    instructions:
      "Local Remotion Video Studio MCP Server. Use remotion_studio_info to orient, remotion_typecheck before rendering, remotion_render_still (with inline PNG vision) for visual QA, and remotion_render_video to export final MP4/WebM/GIF videos.",
  }
);

server.registerTool(
  "remotion_studio_info",
  {
    title: "Remotion Studio Info",
    description:
      "Inspect the local Remotion project directory, composition files, rendered files in out/, and whether Remotion Studio dev server is running.",
    inputSchema: {
      projectDir: z.string().optional().describe("Optional override path to a Remotion project"),
      studioPort: z.number().optional().describe("Port to check for Remotion Studio (default 3030)"),
    },
    annotations: { readOnlyHint: true },
  },
  async ({ projectDir, studioPort }) => {
    const cwd = resolveProjectDir(projectDir);
    const port = studioPort || 3030;
    const exists = fs.existsSync(cwd);
    const compsDir = path.join(cwd, "src", "compositions");
    const outDir = path.join(cwd, "out");
    const compositionsFiles = fs.existsSync(compsDir)
      ? fs.readdirSync(compsDir).filter((f) => /\.(tsx|ts|jsx|js)$/.test(f))
      : [];
    const outputFiles = fs.existsSync(outDir)
      ? fs.readdirSync(outDir).map((f) => {
          const full = path.join(outDir, f);
          const stat = fs.statSync(full);
          return { name: f, path: full, sizeBytes: stat.size, modified: stat.mtime.toISOString() };
        })
      : [];
    const studioListening = await checkPortOpen(port);

    return {
      content: [
        jsonText({
          ok: exists,
          projectDir: cwd,
          studioListening,
          studioUrl: studioListening ? `http://localhost:${port}` : null,
          compositionsFiles,
          outputFiles,
        }),
      ],
    };
  }
);

server.registerTool(
  "remotion_typecheck",
  {
    title: "Remotion Typecheck",
    description: "Run TypeScript typecheck (tsc --noEmit) on the Remotion project.",
    inputSchema: {
      projectDir: z.string().optional().describe("Optional override path to a Remotion project"),
    },
    annotations: { readOnlyHint: true },
  },
  async ({ projectDir }) => {
    const cwd = resolveProjectDir(projectDir);
    const res = await runCommand("npx", ["tsc", "--noEmit"], cwd, 60000);
    return { content: [jsonText(res)] };
  }
);

server.registerTool(
  "remotion_list_compositions",
  {
    title: "List Remotion Compositions",
    description:
      "List all registered Remotion compositions (ID, width, height, fps, durationInFrames) via `remotion compositions`.",
    inputSchema: {
      projectDir: z.string().optional().describe("Optional override path to a Remotion project"),
    },
    annotations: { readOnlyHint: true },
  },
  async ({ projectDir }) => {
    const cwd = resolveProjectDir(projectDir);
    const res = await runCommand("npx", ["remotion", "compositions", "--quiet"], cwd, 120000);
    return { content: [jsonText(res)] };
  }
);

server.registerTool(
  "remotion_render_still",
  {
    title: "Render Still Frame (Inline PNG Vision)",
    description:
      "Render a single frame of a Remotion composition to PNG and return the image inline for visual QA.",
    inputSchema: {
      compositionId: z.string().describe("Composition ID (e.g., SketchExplainerReel, KineticStudio16x9)"),
      frame: z.number().int().min(0).default(0).describe("Frame number to render (0-based)"),
      outputPath: z
        .string()
        .optional()
        .describe("Optional output PNG path (defaults to out/qa_<comp>_f<frame>.png)"),
      props: z.record(z.unknown()).optional().describe("Optional input props JSON object"),
      scale: z.number().min(0.2).max(2).optional().describe("Output scale multiplier (default 0.5 for fast QA)"),
      returnImage: z.boolean().optional().describe("Attach inline PNG ImageContent (default true)"),
      projectDir: z.string().optional().describe("Optional override path to a Remotion project"),
    },
  },
  async ({ compositionId, frame, outputPath, props, scale, returnImage = true, projectDir }) => {
    const cwd = resolveProjectDir(projectDir);
    const outDir = path.join(cwd, "out");
    fs.mkdirSync(outDir, { recursive: true });
    const targetOut = outputPath
      ? path.isAbsolute(outputPath)
        ? outputPath
        : path.join(cwd, outputPath)
      : path.join(outDir, `qa_${compositionId}_f${frame}.png`);

    const args = [
      "remotion",
      "still",
      compositionId,
      `"${targetOut}"`,
      `--frame=${frame}`,
      `--image-format=png`,
      `--scale=${scale ?? 0.5}`,
    ];
    let propsFile = null;
    if (props) {
      propsFile = path.join(outDir, `_props_${Date.now()}.json`);
      fs.writeFileSync(propsFile, JSON.stringify(props), "utf8");
      args.push(`--props="${propsFile}"`);
    }

    const res = await runCommand("npx", args, cwd, 180000);
    if (propsFile && fs.existsSync(propsFile)) {
      fs.unlinkSync(propsFile);
    }

    const exists = fs.existsSync(targetOut);
    const sizeBytes = exists ? fs.statSync(targetOut).size : 0;
    const content = [
      jsonText({
        ok: res.ok && exists,
        compositionId,
        frame,
        outputPath: targetOut,
        sizeBytes,
        stderr: res.ok ? undefined : res.stderr,
        stdout: res.ok ? undefined : res.stdout,
      }),
    ];

    if (res.ok && exists && returnImage) {
      const base64 = fs.readFileSync(targetOut).toString("base64");
      content.push({
        type: "image",
        data: base64,
        mimeType: "image/png",
      });
    }

    return { content };
  }
);

server.registerTool(
  "remotion_render_video",
  {
    title: "Render Remotion Video",
    description:
      "Render a Remotion composition to MP4, WebM, or GIF using Remotion's bundled Chromium + FFmpeg.",
    inputSchema: {
      compositionId: z.string().describe("Composition ID to render"),
      outputPath: z
        .string()
        .optional()
        .describe("Output file path (defaults to out/<compositionId>.mp4)"),
      props: z.record(z.unknown()).optional().describe("Optional input props JSON object"),
      codec: z
        .enum(["h264", "h265", "vp8", "vp9", "prores", "gif"])
        .optional()
        .describe("Video codec (default h264)"),
      crf: z.number().int().min(1).max(51).optional().describe("CRF quality (lower = higher quality)"),
      projectDir: z.string().optional().describe("Optional override path to a Remotion project"),
    },
  },
  async ({ compositionId, outputPath, props, codec, crf, projectDir }) => {
    const cwd = resolveProjectDir(projectDir);
    const outDir = path.join(cwd, "out");
    fs.mkdirSync(outDir, { recursive: true });
    const ext = codec === "gif" ? "gif" : codec === "vp8" || codec === "vp9" ? "webm" : "mp4";
    const targetOut = outputPath
      ? path.isAbsolute(outputPath)
        ? outputPath
        : path.join(cwd, outputPath)
      : path.join(outDir, `${compositionId}.${ext}`);

    const args = ["remotion", "render", compositionId, `"${targetOut}"`];
    if (codec) args.push(`--codec=${codec}`);
    if (crf !== undefined) args.push(`--crf=${crf}`);

    let propsFile = null;
    if (props) {
      propsFile = path.join(outDir, `_props_${Date.now()}.json`);
      fs.writeFileSync(propsFile, JSON.stringify(props), "utf8");
      args.push(`--props="${propsFile}"`);
    }

    const start = Date.now();
    const res = await runCommand("npx", args, cwd, 600000);
    if (propsFile && fs.existsSync(propsFile)) {
      fs.unlinkSync(propsFile);
    }

    const exists = fs.existsSync(targetOut);
    const sizeBytes = exists ? fs.statSync(targetOut).size : 0;

    return {
      content: [
        jsonText({
          ok: res.ok && exists,
          compositionId,
          outputPath: targetOut,
          sizeBytes,
          elapsedSec: Math.round((Date.now() - start) / 100) / 10,
          stderr: res.ok ? undefined : res.stderr,
          stdout: res.stdout.slice(-1500),
        }),
      ],
    };
  }
);

server.registerTool(
  "remotion_ffmpeg",
  {
    title: "Remotion Bundled FFmpeg / FFprobe",
    description:
      "Run Remotion's bundled ffmpeg or ffprobe command (useful for inspecting media duration, converting audio, or extracting clips without a separate system FFmpeg install).",
    inputSchema: {
      tool: z.enum(["ffmpeg", "ffprobe"]).default("ffprobe").describe("Which bundled binary to run"),
      args: z.array(z.string()).describe("CLI arguments to pass to ffmpeg or ffprobe"),
      projectDir: z.string().optional().describe("Optional override path to a Remotion project"),
    },
  },
  async ({ tool, args, projectDir }) => {
    const cwd = resolveProjectDir(projectDir);
    const quotedArgs = args.map((a) => (/\s/.test(a) && !a.startsWith('"') ? `"${a}"` : a));
    const res = await runCommand("npx", ["remotion", tool, ...quotedArgs], cwd, 120000);
    return { content: [jsonText(res)] };
  }
);

server.registerTool(
  "remotion_generate_voiceover",
  {
    title: "Generate Natural Human-Like Voiceover + Word Timestamps",
    description:
      "Generate a warm, natural Indonesian/English female (or male) neural voiceover MP3 in public/ plus frame-accurate word-level timestamps JSON in src/data/ for karaoke captions.",
    inputSchema: {
      provider: z
        .enum(["auto", "gemini", "edge"])
        .default("auto")
        .describe("TTS provider: 'auto' (uses Gemini Native Audio TTS when GEMINI_API_KEY is set, else free Edge EmmaMultilingual), 'gemini', or 'edge'"),
      voice: z
        .string()
        .default("Aoede")
        .describe("Voice ID ('Aoede' default natural Indonesian female, or 'Kore'/'Zephyr' for Gemini Native Audio TTS; or 'en-US-EmmaMultilingualNeural' for Edge)"),
      fps: z.number().int().min(1).max(120).default(30),
      generateBgm: z.boolean().default(true).describe("Also generate a soft warm lo-fi BGM bed in public/bgm.mp3"),
      stylePrompt: z.string().optional().describe("Optional acting/style direction prompt (used when provider='gemini')"),
      outputAudio: z
        .string()
        .optional()
        .describe("Relative output audio path (default: public/voiceover.mp3)"),
      outputCues: z
        .string()
        .optional()
        .describe("Relative output JSON cues path (default: src/data/voiceover-cues.json)"),
      segments: z
        .array(
          z.object({
            text: z.string().describe("Natural conversational spoken phrase"),
            rate: z.string().optional().describe("Speaking rate variation e.g. '+3%' or '+2%'"),
            pitch: z.string().optional().describe("Pitch micro-variation e.g. '+0Hz' or '+1Hz'"),
            pause_ms: z.number().int().min(0).max(2000).optional().describe("Human breath pause after phrase in ms"),
            highlights: z.array(z.string()).optional().describe("Keywords to highlight in karaoke captions"),
          })
        )
        .min(1)
        .describe("Ordered list of spoken phrase segments"),
      projectDir: z.string().optional().describe("Optional override path to a Remotion project"),
    },
  },
  async ({ provider, voice, fps, generateBgm, stylePrompt, outputAudio, outputCues, segments, projectDir }) => {
    const cwd = resolveProjectDir(projectDir);
    const venvPy =
      process.platform === "win32"
        ? path.join(cwd, ".venv", "Scripts", "python.exe")
        : path.join(cwd, ".venv", "bin", "python");
    const pyBin = fs.existsSync(venvPy) ? `"${venvPy}"` : "python";
    const scriptPath = path.join(cwd, "scripts", "generate-voiceover.py");

    const tmpDir = path.join(cwd, "out");
    fs.mkdirSync(tmpDir, { recursive: true });
    const cfgFile = path.join(tmpDir, `_vo_cfg_${Date.now()}.json`);
    fs.writeFileSync(
      cfgFile,
      JSON.stringify({ provider, voice, fps, generateBgm, stylePrompt, outputAudio, outputCues, segments }, null, 2),
      "utf8"
    );

    const res = await runCommand(pyBin, [`"${scriptPath}"`, `"${cfgFile}"`], cwd, 120000);
    if (fs.existsSync(cfgFile)) {
      fs.unlinkSync(cfgFile);
    }

    if (res.ok) {
      try {
        return { content: [jsonText(JSON.parse(res.stdout))] };
      } catch {
        return { content: [jsonText(res)] };
      }
    }
    return { content: [jsonText(res)] };
  }
);

const transport = new StdioServerTransport();
await server.connect(transport);
console.error("[remotion-studio-mcp] Ready on stdio (v1.1.0 | 7 tools)");
