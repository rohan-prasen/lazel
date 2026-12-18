"use client";

import { Check, TerminalWindow, WarningCircle } from "@phosphor-icons/react";
import * as React from "react";
import { Toaster as SonnerToaster, type ToasterProps } from "sonner";

export function Toaster(props: ToasterProps) {
  return (
    <SonnerToaster
      theme="dark"
      position="bottom-right"
      gap={10}
      visibleToasts={3}
      duration={2600}
      offset={{ bottom: 20, right: 20, left: 20 }}
      mobileOffset={{ bottom: 16, right: 16, left: 16 }}
      icons={{
        success: <Check size={16} weight="bold" className="lazel-toast-icon" />,
        info: <TerminalWindow size={16} weight="regular" className="lazel-toast-icon" />,
        warning: <WarningCircle size={16} weight="regular" className="lazel-toast-icon" />,
        error: <WarningCircle size={16} weight="regular" className="lazel-toast-icon" />,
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
