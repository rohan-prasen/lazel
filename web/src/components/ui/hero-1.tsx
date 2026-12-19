"use client";

import { ArrowRight, ArrowUpRight } from "lucide-react";
import { Fragment } from "react";
import { Button } from "@/components/ui/button";

interface HeroProps {
  repo: string;
  title: string;
  subtitle: string;
  detail: string;
  ctaHref: string;
}

export function Hero({ repo, title, subtitle, detail, ctaHref }: HeroProps) {
  const lines = title.split("\n");
  let wordIndex = 0;

  return (
    <section id="hero-thesis" className="launch-hero" aria-labelledby="intro">
      <h1 id="intro">
        {lines.map((line, lineIdx) => {
          const words = line.split(" ");
          return (
            <Fragment key={lineIdx}>
              {lineIdx > 0 && "\n"}
              {words.map((word, idx) => {
                const current = wordIndex++;
                return (
                  <Fragment key={`${lineIdx}-${idx}`}>
                    {idx > 0 && " "}
                    <span className="hero-word" style={{ ["--word-i" as string]: current }}>
                      {word}
                    </span>
                  </Fragment>
                );
              })}
            </Fragment>
          );
        })}
      </h1>
      <p className="hero-lead">{subtitle} <span>{detail}</span></p>
      <div className="hero-actions">
        <Button asChild>
          <a href={ctaHref}>Get started <ArrowRight size={17} aria-hidden="true" /></a>
        </Button>
        <Button asChild variant="secondary">
          <a href={repo}>View on GitHub <ArrowUpRight size={17} aria-hidden="true" /></a>
        </Button>
      </div>
      <div className="hero-horizon" aria-hidden="true" />
    </section>
  );
}
