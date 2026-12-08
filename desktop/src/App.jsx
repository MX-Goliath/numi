import { useState, useEffect, useCallback } from "react";
import { MultiEditor } from "./MultiEditor.jsx";
import "./App.css";
import { AppCalc } from "./app_calc.js";
import { Toggle } from "./Toggle.jsx";

const calc = new AppCalc((_method, { text }) => window.electronAPI.numiModelCalc(text));
const emptyValues = [];
const platform = window.electronAPI.platform;
const usesCustomTitleBar = platform === "win32" || platform === "linux";

function App() {
  const [text, setText] = useState(() => (localStorage.getItem("text") || "").replace(/\r\n?/g, "\n"));
  const [calculation, setCalculation] = useState();
  const [version, setVersion] = useState("0.0");
  const [updateAvailable, setUpdateAvailable] = useState(false);
  const [updateDisabled, setUpdateDisabled] = useState(false);
  const [hint, setHint] = useState(undefined);
  const [highPrecisionToggle, setHighPrecisionToggle] = useState(false);
  const precision = highPrecisionToggle ? 7 : 2;
  const currentCalculation = calculation?.text === text && calculation.precision === precision
    ? calculation
    : undefined;
  const status = hint ?? currentCalculation?.error;

  useEffect(() => {
    window.electronAPI.getAppVersion().then(setVersion);
    const updateDownloadedHandler = () => setUpdateAvailable(true);
    window.electronAPI.ipcRenderer.on("has-update", updateDownloadedHandler);
    return () => {
      window.electronAPI.ipcRenderer.removeListener("has-update", updateDownloadedHandler);
    };
  }, []);

  useEffect(() => {
    let active = true;
    calc.calculate(text, precision).then(
      (values) => {
        if (active) setCalculation({ text, precision, values });
      },
      (error) => {
        if (!active) return;
        console.error("Calculation failed", error);
        setCalculation({ text, precision, error: "Calculation unavailable" });
      },
    );
    return () => { active = false; };
  }, [text, precision]);

  const onChangeHandler = useCallback((text) => {
    setText(text);
    try {
      localStorage.setItem("text", text);
    } catch (error) {
      console.error("Could not save calculator text", error);
    }
  }, []);

  const onUpdateTap = useCallback(async () => {
    await window.electronAPI.installUpdate();
  }, []);

  const onHint = useCallback((text) => {
    setHint(text);
  }, []);

  const onPrecisionToggle = useCallback(
    (toggleOn) => {
      setHighPrecisionToggle(toggleOn);
    },
    [highPrecisionToggle],
  );

  const onPrecisionToggleMouseEnter = useCallback(() => {
    setHint("High Precision");
  }, []);

  const onPrecisionToggleMouseLeave = useCallback(() => {
    setHint(undefined);
  }, []);

  return (
    <div className="app">
      {usesCustomTitleBar && (
        <div className="titlebar" role="group" aria-label="Window controls">
          <button
            type="button"
            id="minimize"
            className="control"
            aria-label="Minimize window"
            onClick={() => window.electronAPI.windowControl("minimize")}
          />
          {platform === "win32" && (
            <button
              type="button"
              id="maximize"
              className="control"
              aria-label="Maximize or restore window"
              onClick={() => window.electronAPI.windowControl("maximize")}
            />
          )}
          <button
            type="button"
            id="close"
            className="control"
            aria-label="Close window"
            onClick={() => window.electronAPI.windowControl("close")}
          />
        </div>
      )}
      <div className="editor_container">
        <MultiEditor
          key="editor"
          text={text}
          values={currentCalculation?.values ?? emptyValues}
          onChange={onChangeHandler}
          onHint={onHint}
        />
      </div>
      <div className="bottombar">
        <div className="version">v{version}</div>
        {updateAvailable && !updateDisabled && (
          <div
            className={`update ${hint !== undefined ? "hidden" : ""}`}
            onClick={onUpdateTap}
          >
            Update available
          </div>
        )}
        <div className={`hint ${status !== undefined ? "" : "hidden"}`} role="status">
          {status}
        </div>
        <div className="precision">
          <Toggle
            initPosition={highPrecisionToggle}
            onChange={onPrecisionToggle}
            onMouseEnter={onPrecisionToggleMouseEnter}
            onMouseLeave={onPrecisionToggleMouseLeave}
          />
        </div>
      </div>
    </div>
  );
}

export default App;
