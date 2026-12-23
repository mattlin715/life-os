import React from "react";
import ReactDOM from "react-dom/client";
import "./styles.css";

const root = ReactDOM.createRoot(document.getElementById("root") as HTMLElement);

async function mountRoot() {
  if (import.meta.env.VITE_LIFE_OS_FULL === "1") {
    const { start } = await import("./android-v15-full/v15/activity.mjs");
    const phone = document.createElement("div");
    phone.id = "life-os-v15";
    phone.className = "viz-dotted-background";
    document.documentElement.lang = "zh-Hant";
    document.getElementById("root")!.replaceChildren(phone);
    try {
      await start(phone);
    } catch {
      phone.textContent = "暫時無法安全開啟，請保留原有資料。";
    }
    return;
  }
  if (import.meta.env.VITE_LIFE_OS_ANDROID_A === "1") {
    const { AndroidAApp } = await import("./android-v15-a/AndroidAApp");
    root.render(<React.StrictMode><AndroidAApp /></React.StrictMode>);
    return;
  }
  if (import.meta.env.VITE_LIFE_OS_ANDROID_M2C === "1") {
    const { AndroidM2CApp } = await import("./android-m2c/AndroidM2CApp");
    await import("./android-m2c/android-m2c.css");
    root.render(<React.StrictMode><AndroidM2CApp /></React.StrictMode>);
    return;
  }
  if (import.meta.env.VITE_LIFE_OS_ANDROID_M2B === "1") {
    const { AndroidM2BApp } = await import("./android-m2b/AndroidM2BApp");
    await import("./android-m2b/android-m2b.css");
    root.render(<React.StrictMode><AndroidM2BApp /></React.StrictMode>);
    return;
  }
  if (import.meta.env.VITE_LIFE_OS_ANDROID_M2A === "1") {
    const { AndroidM2AApp } = await import("./android-m2a/AndroidM2AApp");
    await import("./android-m2a/android-m2a.css");
    root.render(
      <React.StrictMode>
        <AndroidM2AApp />
      </React.StrictMode>,
    );
    return;
  }

  if (import.meta.env.VITE_LIFE_OS_ANDROID_M1 === "1") {
    const { AndroidM1App } = await import("./android-m1/AndroidM1App");
    await import("./android-m1/android-m1.css");
    root.render(
      <React.StrictMode>
        <AndroidM1App />
      </React.StrictMode>,
    );
    return;
  }

  if (import.meta.env.VITE_LIFE_OS_ANDROID_FEASIBILITY_M0 === "1") {
    const { AndroidFeasibilityApp } = await import("./android-m0/AndroidFeasibilityApp");
    await import("./android-m0/android-feasibility-m0.css");
    root.render(
      <React.StrictMode>
        <AndroidFeasibilityApp />
      </React.StrictMode>,
    );
    return;
  }

  const { App } = await import("./app/App");
  root.render(
    <React.StrictMode>
      <App />
    </React.StrictMode>,
  );
}

void mountRoot();
