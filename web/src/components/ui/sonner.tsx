"use client";

import * as React from "react";
import { Toaster as SonnerToaster, type ToasterProps } from "sonner";

function CheckCircleIcon() {
  return (
    <svg
      viewBox="0 0 24 24"
      className="lazel-toast-icon is-success"
      aria-hidden="true"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.75"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <circle cx="12" cy="12" r="9" />
      <path d="m8.5 12.2 2.3 2.3 4.7-4.8" />
    </svg>
  );
}

function SignalInfoIcon() {
  return (
    <svg
      viewBox="0 0 24 24"
      className="lazel-toast-icon is-info"
      aria-hidden="true"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.75"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="m4 6 6 6-6 6m8 0h8" />
    </svg>
  );
}

function WarningIcon() {
  return (
    <svg
      viewBox="0 0 24 24"
      className="lazel-toast-icon is-warning"
      aria-hidden="true"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.75"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d="M12 4 3 20h18L12 4Z" />
      <path d="M12 10v4.5M12 17.5h.01" />
    </svg>
  );
}

export function Toaster(props: ToasterProps) {
  return (
    <SonnerToaster
      theme="dark"
      position="bottom-right"
      gap={10}
      visibleToasts={3}
      duration={2800}
      offset={{ bottom: 20, right: 20, left: 20 }}
      mobileOffset={{ bottom: 16, right: 16, left: 16 }}
      icons={{
        success: <CheckCircleIcon />,
        info: <SignalInfoIcon />,
        warning: <WarningIcon />,
        error: <WarningIcon />,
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
          success: "lazel-toast-success",
          info: "lazel-toast-info",
          warning: "lazel-toast-warning",
          error: "lazel-toast-error",
        },
      }}
      {...props}
    />
  );
}

export default Toaster;
