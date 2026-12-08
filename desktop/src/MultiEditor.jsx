import { useState, useRef, useEffect, useLayoutEffect } from "react";
import "./MultiEditor.css";

export function MultiEditor({ text, values, onChange, onHint }) {
	const [componentWidth, setComponentWidth] = useState(0);
	const [isComposing, setIsComposing] = useState(false);
	const inputRef = useRef(null);
	const highlightRef = useRef(null);
	const componentRef = useRef(null);
	const resultWidth = Math.min(Math.max(componentWidth * 0.35, 100), 300);
	const showSeparator = values.some(({ value }) => (
		value && (value.length >= 11 || (componentWidth > 0 && componentWidth < 430))
	));

	useEffect(() => {
		inputRef.current.focus();
		const resizeObserver = new ResizeObserver(([entry]) => {
			setComponentWidth(entry.contentRect.width);
		});
		resizeObserver.observe(componentRef.current);
		return () => resizeObserver.disconnect();
	}, []);

	function syncScroll() {
		highlightRef.current.scrollTop = inputRef.current.scrollTop;
	}

	useLayoutEffect(syncScroll);

	return (
		<div
			className={isComposing ? "multieditor composing" : "multieditor"}
			ref={componentRef}
			style={{ "--result-width": `${resultWidth}px` }}
		>
			<textarea
				ref={inputRef}
				className="editor"
				aria-label="Calculator input"
				spellCheck={false}
				value={text}
				onChange={(event) => onChange(event.target.value)}
				onScroll={syncScroll}
				onCompositionStart={() => setIsComposing(true)}
				onCompositionEnd={() => setIsComposing(false)}
			/>
			{showSeparator && <div className="separator" />}
			<div ref={highlightRef} className="highlights">
				{text.split("\n").map((line, index) => (
					<CalcLine key={index} line={line} result={values[index]} onHint={onHint} />
				))}
			</div>
		</div>
	);
}

const highlightClasses = {
	Number: "sh_number",
	Op: "sh_op",
	Unit: "sh_unit",
	Func: "sh_func",
	Var: "sh_var",
};

function CalcLine({ line, result, onHint }) {
	const value = result?.value;
	const tokens = result?.tokens;

	async function copyResult() {
		try {
			await navigator.clipboard.writeText(value);
			onHint("Copied!");
		} catch (error) {
			console.error("Failed to copy result", error);
			onHint("Could not copy");
		}
	}

	return (
		<div className="line">
			<span className="input" aria-hidden="true">
				{tokens ? tokens.map(({ string, stype }, index) => (
					<span className={highlightClasses[stype]} key={index}>{string}</span>
				)) : line}
			</span>
			{value && (
				<span className="result">
					<button
						type="button"
						className="value"
						title={value}
						onClick={copyResult}
						onMouseEnter={() => onHint("Click to copy")}
						onMouseLeave={() => onHint(undefined)}
					>
						{value}
					</button>
				</span>
			)}
		</div>
	);
}
