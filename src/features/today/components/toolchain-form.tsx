import { zodResolver } from "@hookform/resolvers/zod";
import { useForm } from "react-hook-form";
import { z } from "zod";

import { useInteractionStore } from "@/app/stores/interaction-store";
import {
  Button,
  Form,
  FormControl,
  FormDescription,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
  Input,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui";

const toolchainProofSchema = z.object({
  habitName: z
    .string()
    .trim()
    .min(1, "Enter a name.")
    .max(80, "Keep the name under 80 characters."),
  kind: z.enum(["habit", "anti-habit"]),
});

type ToolchainProofValues = z.infer<typeof toolchainProofSchema>;

export function ToolchainForm() {
  const proofMessage = useInteractionStore((state) => state.proofMessage);
  const setProofMessage = useInteractionStore((state) => state.setProofMessage);
  const form = useForm<ToolchainProofValues>({
    resolver: zodResolver(toolchainProofSchema),
    defaultValues: {
      habitName: "",
      kind: "habit",
    },
  });

  function handleSubmit(values: ToolchainProofValues) {
    const kindLabel = values.kind === "anti-habit" ? "anti-habit" : "habit";
    setProofMessage(
      `Form pattern ready for the ${kindLabel} “${values.habitName}”.`,
    );
  }

  return (
    <Form {...form}>
      <form
        className="space-y-5"
        onSubmit={(event) => void form.handleSubmit(handleSubmit)(event)}
      >
        <FormField
          control={form.control}
          name="habitName"
          render={({ field }) => (
            <FormItem>
              <FormLabel>Example habit name</FormLabel>
              <FormControl>
                <Input
                  autoComplete="off"
                  placeholder="Read a book"
                  {...field}
                />
              </FormControl>
              <FormDescription>
                This Phase 0 form proves validation only; it does not persist a
                habit.
              </FormDescription>
              <FormMessage />
            </FormItem>
          )}
        />

        <FormField
          control={form.control}
          name="kind"
          render={({ field }) => (
            <FormItem>
              <FormLabel>Kind</FormLabel>
              <Select onValueChange={field.onChange} value={field.value}>
                <FormControl>
                  <SelectTrigger>
                    <SelectValue placeholder="Choose a kind" />
                  </SelectTrigger>
                </FormControl>
                <SelectContent>
                  <SelectItem value="habit">Habit</SelectItem>
                  <SelectItem value="anti-habit">Anti-habit</SelectItem>
                </SelectContent>
              </Select>
              <FormMessage />
            </FormItem>
          )}
        />

        <Button type="submit">Validate scaffold</Button>
        <p aria-live="polite" className="text-status-success min-h-5 text-sm">
          {proofMessage}
        </p>
      </form>
    </Form>
  );
}
