"use client";

import { Check, TerminalWindow, WarningCircle } from "@phosphor-icons/react";
import * as React from "react";
import { Toaster as SonnerToaster, type ToasterProps } from "sonner";

import { useResolvedTheme } from "@/lib/theme";

export function Toaster(props: ToasterProps) {
  const theme = useResolvedTheme();

  return (
    <SonnerToaster
      theme={theme}
      position="bottom-right"
      gap={10}
      visibleToasts={3}
      duration={2600}
      offset={{ bottom: 20, right: 20, left: 20 }}
      mobileOffset={{ bottom: 16, right: 16, left: 16 }}
      icons={{
        success: <Check size={15} weight="bold" className="lazel-toast-icon" />,
        info: <TerminalWindow size={15} weight="regular" className="lazel-toast-icon" />,
        warning: <WarningCircle size={15} weight="regular" className="lazel-toast-icon" />,
        error: <WarningCircle size={15} weight="regular" className="lazel-toast-icon" />,
      }}
      toastOptions={{
        unstyled: true,
        classNames: {
          toast: "lazel-toast",
          title: "lazel-toast-title",
          description: "lazel-toast-desc",
          content: "lazel-toast-content",
          icon: "lazel-toast-icon-wrap",
          actionButton: "lazel-toast-action",
          cancelButton: "lazel-toast-cancel",
          closeButton: "lazel-toast-close",
        },
      }}
      {...props}
    />
  );
}

export default Toaster;
