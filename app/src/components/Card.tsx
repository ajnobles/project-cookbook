import { type ReactNode, useId, useState } from "react";
import DropdownIcon from "../icons/DropdownIcon";
import "../css/Card.css";

interface Props {
  title: string;
  /** A few words on what's inside, shown while the card is closed. */
  summary: string;
  children: ReactNode;
}

/** A box with a title that opens and closes it. Starts open. */
export default function Card(props: Props) {
  const [isOpen, setIsOpen] = useState(true);
  const bodyId = useId();
  return (
    <section className={`card${isOpen ? " open" : ""}`}>
      <h3>
        <button
          className="card-toggle"
          aria-expanded={isOpen}
          aria-controls={bodyId}
          onClick={() => setIsOpen(!isOpen)}
        >
          <DropdownIcon />
          {props.title}
          {!isOpen && <span className="card-summary">{props.summary}</span>}
        </button>
      </h3>
      {/* Hidden, not removed, so closing it can't lose a change that's waiting to be saved */}
      <div id={bodyId} className="card-body" hidden={!isOpen}>
        {props.children}
      </div>
    </section>
  );
}
